//! SigmaOS-data-relevance — persistent scorer store CLI.
//!
//! Commands:
//!   add <id> <name> <context> <threshold>
//!   list
//!   remove <id>
//!   stats
//!
//! State: `--file PATH`, `$SIGMAOS_DATA_RELEVANCE_FILE`, else
//! `$XDG_STATE_HOME/sigmaos/data-relevance.json`.

use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_data_relevance::{DataRelevance, RelevanceScorer};

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-data-relevance: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-data-relevance [--file PATH] <command>\n\
         \n\
         commands:\n\
         \x20 add <id> <name> <context> <threshold>\n\
         \x20 list\n\
         \x20 remove <id>\n\
         \x20 stats";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn state_path(args: &[String]) -> Result<(PathBuf, Vec<String>), ExitCode> {
    let mut path = std::env::var("SIGMAOS_DATA_RELEVANCE_FILE")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("XDG_STATE_HOME")
                .ok()
                .map(|d| PathBuf::from(d).join("sigmaos/data-relevance.json"))
        })
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/state/sigmaos/data-relevance.json"))
        })
        .unwrap_or_else(|| PathBuf::from("data-relevance.json"));
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--file" {
            match it.next() {
                Some(p) => path = PathBuf::from(p),
                None => return Err(fail("--file requires a path")),
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((path, rest))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let (path, rest) = match state_path(&args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let Some((cmd, cmd_args)) = rest.split_first() else {
        usage();
    };
    let mut mgr = match DataRelevance::load_from(&path) {
        Ok(m) => m,
        Err(e) => return fail(format!("cannot load {}: {e}", path.display())),
    };
    let mut dirty = false;

    let code = match cmd.as_str() {
        "add" => {
            let (Some(id), Some(name), Some(context), Some(threshold)) = (
                cmd_args.first(),
                cmd_args.get(1),
                cmd_args.get(2),
                cmd_args.get(3),
            ) else {
                return fail("usage: add <id> <name> <context> <threshold>");
            };
            let item = RelevanceScorer {
                id: id.clone(),
                name: name.clone(),
                context: context.clone(),
                threshold: threshold.clone(),
            };
            if let Err(e) = mgr.add_scorer(item) {
                return fail(e);
            }
            dirty = true;
            ExitCode::SUCCESS
        }
        "list" => {
            for it in mgr.items() {
                println!("{}	{}	{}	{}", it.id, it.name, it.context, it.threshold);
            }
            ExitCode::SUCCESS
        }
        "remove" => match cmd_args.first() {
            Some(id) => {
                if mgr.remove(id).is_some() {
                    dirty = true;
                    ExitCode::SUCCESS
                } else {
                    fail(format!("no such scorer: {id}"))
                }
            }
            None => fail("remove requires an id"),
        },
        "stats" => {
            println!("scorers: {}", mgr.scorer_count());
            ExitCode::SUCCESS
        }
        _ => usage(),
    };

    if dirty {
        if let Err(e) = mgr.save_to(&path) {
            return fail(format!("cannot save {}: {e}", path.display()));
        }
    }
    code
}
