//! Turns the two official JSON files into a flat list of searchable entries.
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct Entry {
    pub kind: &'static str,
    /// Class or prototype that owns this member; empty for top-level entries.
    pub parent: String,
    pub name: String,
    pub signature: String,
    pub body: String,
    /// Class or prototype this one inherits from.
    pub inherits: Option<String>,
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or("")
}

fn list<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v[key].as_array().map_or(&[], Vec::as_slice)
}

fn flag(v: &Value, key: &str) -> bool {
    v[key].as_bool().unwrap_or(false)
}

fn opt(v: &Value) -> &'static str {
    if flag(v, "optional") { "?" } else { "" }
}

/// Renders a type from either API file as one line.
pub fn type_str(t: &Value) -> String {
    let Some(kind) = t["complex_type"].as_str() else {
        return t.as_str().unwrap_or("").to_string();
    };
    let sub = |key: &str| type_str(&t[key]);
    match kind {
        "array" => format!("array[{}]", sub("value")),
        "dictionary" => format!("dict[{}, {}]", sub("key"), sub("value")),
        "LuaCustomTable" => format!("LuaCustomTable[{}, {}]", sub("key"), sub("value")),
        "LuaLazyLoadedValue" => format!("LuaLazyLoadedValue[{}]", sub("value")),
        "type" => sub("value"),
        "literal" => t["value"].to_string(),
        "union" => join(list(t, "options"), " | "),
        "tuple" => format!("{{{}}}", join(list(t, "values"), ", ")),
        "function" => format!("function({})", join(list(t, "parameters"), ", ")),
        "table" => format!("{{{}}}", params(list(t, "parameters"))),
        "LuaStruct" => format!("{{{}}}", params(list(t, "attributes"))),
        other => other.to_string(),
    }
}

fn join(types: &[Value], sep: &str) -> String {
    types.iter().map(type_str).collect::<Vec<_>>().join(sep)
}

fn value_type(v: &Value) -> String {
    ["type", "read_type", "write_type"].iter().map(|k| &v[*k]).find(|t| !t.is_null()).map(type_str).unwrap_or_default()
}

fn params(ps: &[Value]) -> String {
    ps.iter().map(|p| format!("{}{}: {}", s(p, "name"), opt(p), value_type(p))).collect::<Vec<_>>().join(", ")
}

/// Joins the non-empty parts, one per line.
fn lines(parts: impl IntoIterator<Item = String>) -> String {
    let kept: Vec<_> = parts.into_iter().filter(|p| !p.is_empty()).collect();
    kept.join("\n")
}

fn default_note(v: &Value) -> String {
    match &v["default"] {
        Value::Null => String::new(),
        Value::String(text) => format!("Default: {text}"),
        t if t["complex_type"] == "literal" => format!("Default: {}", t["value"]),
        t => format!("Default: {t}"),
    }
}

/// `name?: Type - description`, one line per field.
fn field(p: &Value) -> String {
    let head = format!("{}{}: {}", s(p, "name"), opt(p), value_type(p));
    let notes = [s(p, "description").to_string(), default_note(p)];
    let notes: Vec<_> = notes.into_iter().filter(|n| !n.is_empty()).collect();
    if notes.is_empty() { head } else { format!("{head} - {}", notes.join(" ")) }
}

/// Fields and allowed values of a type, for the body of a concept or type.
fn type_fields(t: &Value) -> Vec<String> {
    match t["complex_type"].as_str() {
        Some("type") => type_fields(&t["value"]),
        Some("literal") if s(t, "description").is_empty() => vec![format!("value {}", t["value"])],
        Some("literal") => vec![format!("value {}: {}", t["value"], s(t, "description"))],
        Some("union") => list(t, "options").iter().flat_map(type_fields).collect(),
        Some("table" | "LuaStruct") => {
            list(t, "parameters").iter().chain(list(t, "attributes")).map(field).chain(variants(t)).collect()
        }
        _ => vec![],
    }
}

fn variants(v: &Value) -> Vec<String> {
    list(v, "variant_parameter_groups")
        .iter()
        .flat_map(|g| {
            let head = format!("[variant {}] {}", s(g, "name"), s(g, "description"));
            std::iter::once(head.trim_end().to_string()).chain(list(g, "parameters").iter().map(field))
        })
        .collect()
}

fn method_sig(owner: &str, m: &Value) -> String {
    let mut ps = params(list(m, "parameters"));
    if flag(&m["format"], "takes_table") {
        let q = if flag(&m["format"], "table_optional") { "?" } else { "" };
        ps = format!("{{{ps}}}{q}");
    }
    let rets: Vec<_> = list(m, "return_values").iter().map(|r| format!("{}{}", value_type(r), opt(r))).collect();
    let ret = if rets.is_empty() { String::new() } else { format!(" -> {}", rets.join(", ")) };
    let sep = if owner.is_empty() { "" } else { ":" };
    format!("{owner}{sep}{}({ps}){ret}", s(m, "name"))
}

fn method_body(m: &Value) -> String {
    let returns = list(m, "return_values")
        .iter()
        .map(|r| s(r, "description"))
        .filter(|d| !d.is_empty())
        .map(|d| format!("returns: {d}"));
    lines(
        [s(m, "description").to_string()]
            .into_iter()
            .chain(list(m, "parameters").iter().map(field))
            .chain(variants(m))
            .chain(returns),
    )
}

struct Out(Vec<Entry>);

impl Out {
    fn add(&mut self, kind: &'static str, parent: &str, name: &str, signature: String, body: String) {
        self.0.push(Entry { kind, parent: parent.into(), name: name.into(), signature, body, inherits: None });
    }

    /// Adds a top-level entry that may inherit from another one.
    fn add_owner(&mut self, kind: &'static str, v: &Value, signature: String, body: String) {
        self.add(kind, "", s(v, "name"), signature, body);
        self.0.last_mut().unwrap().inherits = v["parent"].as_str().map(Into::into);
    }

    fn defines(&mut self, defs: &[Value], prefix: &str) {
        for d in defs {
            let full = format!("{prefix}.{}", s(d, "name"));
            let values = list(d, "values").iter().map(|v| match s(v, "description") {
                "" => s(v, "name").to_string(),
                text => format!("{} - {text}", s(v, "name")),
            });
            let body = lines([s(d, "description").to_string()].into_iter().chain(values));
            self.add("define", prefix, s(d, "name"), full.clone(), body);
            self.defines(list(d, "subkeys"), &full);
        }
    }
}

fn inherits_note(v: &Value) -> String {
    v["parent"].as_str().map(|p| format!("Inherits: {p}")).unwrap_or_default()
}

pub fn entries(runtime: &Value, prototype: &Value) -> Vec<Entry> {
    let mut out = Out(Vec::with_capacity(13_000));
    for c in list(runtime, "classes") {
        let cname = s(c, "name");
        out.add_owner("class", c, cname.into(), lines([inherits_note(c), s(c, "description").into()]));
        for a in list(c, "attributes") {
            let access = match (a["read_type"].is_null(), a["write_type"].is_null()) {
                (false, false) => "read/write",
                (true, false) => "write-only",
                _ => "read-only",
            };
            let sig = format!("{cname}.{}{}: {} [{access}]", s(a, "name"), opt(a), value_type(a));
            out.add("attribute", cname, s(a, "name"), sig, s(a, "description").into());
        }
        for m in list(c, "methods") {
            out.add("method", cname, s(m, "name"), method_sig(cname, m), method_body(m));
        }
    }
    for e in list(runtime, "events") {
        let body = lines([s(e, "description").into()].into_iter().chain(list(e, "data").iter().map(field)));
        out.add("event", "defines.events", s(e, "name"), format!("defines.events.{}", s(e, "name")), body);
    }
    for c in list(runtime, "concepts") {
        let body = lines([s(c, "description").into()].into_iter().chain(type_fields(&c["type"])));
        out.add("concept", "", s(c, "name"), s(c, "name").into(), body);
    }
    out.defines(list(runtime, "defines"), "defines");
    for f in list(runtime, "global_functions") {
        out.add("global", "", s(f, "name"), method_sig("", f), method_body(f));
    }
    for o in list(runtime, "global_objects") {
        let sig = format!("{}: {}", s(o, "name"), value_type(o));
        out.add("global", "", s(o, "name"), sig, s(o, "description").into());
    }
    for (kind, key) in [("prototype", "prototypes"), ("type", "types")] {
        for p in list(prototype, key) {
            let pname = s(p, "name");
            let typename = p["typename"].as_str().map(|t| format!("type = \"{t}\"")).unwrap_or_default();
            let mut fields = type_fields(&p["type"]);
            if kind == "type" && p["type"]["complex_type"] != "struct" && fields.is_empty() {
                fields = vec![format!("= {}", type_str(&p["type"]))];
            }
            let head = [typename, inherits_note(p), s(p, "description").into()];
            out.add_owner(kind, p, pname.into(), lines(head.into_iter().chain(fields)));
            for f in list(p, "properties") {
                let sig = format!("{pname}.{}{}: {}", s(f, "name"), opt(f), value_type(f));
                out.add("property", pname, s(f, "name"), sig, lines([s(f, "description").into(), default_note(f)]));
            }
        }
    }
    out.0
}
