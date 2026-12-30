//! Where the API files come from: a newer download in the cache, else the copy built into the binary.
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use std::{env, fs};

const FILES: [&str; 2] = ["runtime-api.json", "prototype-api.json"];
const BUILT_IN: [&[u8]; 2] = [include_bytes!("../data/runtime-api.json"), include_bytes!("../data/prototype-api.json")];
const RELEASES: &str = "https://factorio.com/api/latest-releases";
const DOCS: &str = "https://lua-api.factorio.com/latest";

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct Data {
    pub runtime: Value,
    pub prototype: Value,
}

impl Data {
    pub fn version(&self) -> &str {
        self.runtime["application_version"].as_str().unwrap_or("0")
    }

    /// Parses both files and refuses a pair that is incomplete or from two different versions.
    fn parse(raw: [&[u8]; 2]) -> Result<Data> {
        let data = Data { runtime: serde_json::from_slice(raw[0])?, prototype: serde_json::from_slice(raw[1])? };
        let v = &data.runtime["application_version"];
        if !v.is_string() || *v != data.prototype["application_version"] {
            return Err("the two API files are from different versions".into());
        }
        if data.runtime["stage"] != "runtime" || data.prototype["stage"] != "prototype" {
            return Err("unexpected API file format".into());
        }
        for (part, key) in [(&data.runtime, "classes"), (&data.runtime, "events"), (&data.prototype, "prototypes")] {
            if part[key].as_array().is_none_or(Vec::is_empty) {
                return Err(format!("API file has no {key}").into());
            }
        }
        Ok(data)
    }

    fn read(dir: &Path) -> Result<Data> {
        Data::parse([&fs::read(dir.join(FILES[0]))?, &fs::read(dir.join(FILES[1]))?])
    }
}

pub fn newer(a: &str, b: &str) -> bool {
    let parts = |v: &str| v.split('.').map(|p| p.parse().unwrap_or(0)).collect::<Vec<u32>>();
    parts(a) > parts(b)
}

pub fn cache_dir() -> Option<PathBuf> {
    if let Some(dir) = env::var_os("FACTORIO_DOCS_DATA") {
        return Some(dir.into());
    }
    let home = env::var_os("HOME").or_else(|| env::var_os("USERPROFILE"))?;
    Some(Path::new(&home).join(".cache").join("factorio-docs"))
}

pub fn load() -> Data {
    let built_in = Data::parse(BUILT_IN).expect("built-in API data is valid");
    match cache_dir().map(|d| Data::read(&d)) {
        Some(Ok(cached)) if newer(cached.version(), built_in.version()) => cached,
        _ => built_in,
    }
}

fn get(agent: &ureq::Agent, url: &str) -> Result<Vec<u8>> {
    let mut res = agent.get(url).header("User-Agent", "factorio-docs").call()?;
    Ok(res.body_mut().with_config().limit(64 << 20).read_to_vec()?)
}

/// Downloads the latest docs into `dir` if they are newer than `current`. Returns the new version.
pub fn update(dir: &Path, current: &str, timeout: Duration) -> Result<Option<String>> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(timeout)).build().into();
    let releases: Value = serde_json::from_slice(&get(&agent, RELEASES)?)?;
    let latest = releases["experimental"]["headless"].as_str().ok_or("no version in the release list")?;
    if !newer(latest, current) {
        return Ok(None);
    }
    let raw = [get(&agent, &format!("{DOCS}/{}", FILES[0]))?, get(&agent, &format!("{DOCS}/{}", FILES[1]))?];
    let data = Data::parse([&raw[0], &raw[1]])?;
    if !newer(data.version(), current) {
        return Ok(None); // the game is out, its docs are not yet
    }
    fs::create_dir_all(dir)?;
    for (name, bytes) in FILES.iter().zip(&raw) {
        let part = dir.join(format!("{name}.{}.part", std::process::id()));
        fs::write(&part, bytes)?;
        fs::rename(&part, dir.join(name))?;
    }
    Ok(Some(data.version().to_string()))
}

/// True at most once per `every`; remembers the attempt even if the update then fails.
pub fn check_due(dir: &Path, every: Duration) -> bool {
    let mark = dir.join("checked");
    let fresh = fs::metadata(&mark)
        .and_then(|m| m.modified())
        .is_ok_and(|t| SystemTime::now().duration_since(t).unwrap_or_default() < every);
    !fresh && fs::create_dir_all(dir).and_then(|()| fs::write(&mark, "")).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number() {
        assert!(newer("2.1.100", "2.1.28"));
        assert!(newer("2.2.0", "2.1.28"));
        assert!(!newer("2.1.28", "2.1.28"));
        assert!(!newer("2.0.77", "2.1.28"));
    }

    #[test]
    fn broken_or_mismatched_files_are_refused() {
        assert!(Data::parse([BUILT_IN[0], &BUILT_IN[1][..1000]]).is_err());
        assert!(Data::parse([BUILT_IN[0], BUILT_IN[0]]).is_err());
        let other = br#"{"application_version":"0.1","stage":"prototype","prototypes":[1]}"#;
        assert!(Data::parse([BUILT_IN[0], other]).is_err());
    }
}
