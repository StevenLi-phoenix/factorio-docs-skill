mod api;
mod data;
mod search;

use api::Entry;
use clap::{Parser, Subcommand};
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

const KINDS: [&str; 11] =
    ["class", "method", "attribute", "event", "concept", "define", "global", "prototype", "type", "property", "any"];

/// Offline search over the Factorio runtime and prototype API docs.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Search by words, by name (WaitCondition) or by member (LuaEntity.damage)
    Search {
        query: Vec<String>,
        /// Only this kind of entry
        #[arg(short, long, default_value = "any", value_parser = KINDS)]
        kind: String,
        /// List the members of a class or prototype, inherited ones included; words filter them
        #[arg(short, long)]
        parent: Option<String>,
        /// Only entries with exactly this name
        #[arg(short, long)]
        exact: bool,
        /// How many results to print [default: 15; all with --parent or --exact]
        #[arg(short, long)]
        top: Option<usize>,
        /// Print the full text of each result
        #[arg(short, long)]
        verbose: bool,
    },
    /// Show the docs version and what is indexed
    Status {
        /// First look for newer docs, at most once a day; stays quiet when offline
        #[arg(long)]
        auto_update: bool,
    },
    /// Download newer docs from lua-api.factorio.com, if there are any
    Update {
        /// Write the files to this directory instead of the cache
        #[arg(long)]
        into: Option<PathBuf>,
    },
}

fn show(out: &mut impl Write, e: &Entry, verbose: bool) -> io::Result<()> {
    writeln!(out, "[{}] {}", e.kind, e.signature)?;
    let mut body = e.body.trim().to_string();
    if !verbose && let Some((cut, _)) = body.char_indices().nth(200) {
        body.truncate(cut);
        body.push('…');
    }
    for line in body.lines() {
        writeln!(out, "  {line}")?;
    }
    writeln!(out)
}

fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    match cli.cmd {
        Cmd::Search { query, kind, parent, exact, top, verbose } => {
            let query = query.join(" ");
            if query.trim().is_empty() && parent.is_none() {
                return Err("nothing to search for; see `factorio-docs search --help`".into());
            }
            let d = data::load();
            let all = api::entries(&d.runtime, &d.prototype);
            let mut hits = match &parent {
                Some(p) => search::members(&all, p, &query),
                None if exact => search::exact(&all, query.trim()),
                None => search::fulltext(&all, &query),
            };
            hits.retain(|e| kind == "any" || e.kind == kind);
            let label = parent.iter().map(String::as_str).chain([query.as_str()]).collect::<Vec<_>>().join(" ");
            let whole = parent.is_some() || exact;
            let shown = top.unwrap_or(if whole { usize::MAX } else { 15 }).min(hits.len());
            writeln!(out, "# {shown} of {} for {:?} (Factorio {})\n", hits.len(), label.trim(), d.version())?;
            for e in &hits[..shown] {
                show(&mut out, e, verbose)?;
            }
        }
        Cmd::Status { auto_update } => {
            let mut d = data::load();
            if auto_update
                && let Some(dir) = data::cache_dir()
                && data::check_due(&dir, Duration::from_secs(24 * 3600))
            {
                match data::update(&dir, d.version(), Duration::from_secs(20)) {
                    Ok(Some(v)) => {
                        writeln!(out, "Updated {} -> {v}", d.version())?;
                        d = data::load();
                    }
                    Ok(None) => {}
                    Err(e) => writeln!(out, "Could not check for newer docs: {e}")?,
                }
            }
            let mut counts = BTreeMap::new();
            for e in api::entries(&d.runtime, &d.prototype) {
                *counts.entry(e.kind).or_insert(0) += 1;
            }
            let total: i32 = counts.values().sum();
            let list: Vec<_> = counts.iter().map(|(k, n)| format!("{n} {k}")).collect();
            writeln!(out, "Factorio {}: {total} entries ({})", d.version(), list.join(", "))?;
        }
        Cmd::Update { into } => {
            let d = data::load();
            let dir = into.or_else(data::cache_dir).ok_or("no home directory; use --into")?;
            match data::update(&dir, d.version(), Duration::from_secs(120))? {
                Some(v) => writeln!(out, "Updated {} -> {v}", d.version())?,
                None => writeln!(out, "Already up to date (Factorio {})", d.version())?,
            }
        }
    }
    Ok(out.flush()?)
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        // `factorio-docs search ... | head` closes the pipe early; that is not an error
        Err(e) if e.downcast_ref::<io::Error>().is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe) => {
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
