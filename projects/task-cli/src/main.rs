//! Command-line front end for `task_cli`.
//! Usage:
//!   task_cli add <title> [priority 1..=5]
//!   task_cli list
//!   task_cli done <id>
//!   task_cli remove <id>
//!   task_cli stats
//! Data file: `TASK_CLI_FILE` env var or `tasks.txt`.

use std::path::PathBuf;
use std::process::ExitCode;
use task_cli::{TaskError, TaskStore};

fn data_path() -> PathBuf {
    std::env::var_os("TASK_CLI_FILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("tasks.txt"))
}

fn load_store(path: &std::path::Path) -> Result<TaskStore, TaskError> {
    if path.exists() {
        TaskStore::load(path)
    } else {
        Ok(TaskStore::new())
    }
}

fn usage() {
    eprintln!(
        "usage:\n  task_cli add <title> [priority 1-5]\n  task_cli list\n  \
         task_cli done <id>\n  task_cli remove <id>\n  task_cli stats"
    );
}

fn run(args: &[String]) -> Result<(), TaskError> {
    let path = data_path();
    let mut store = load_store(&path)?;
    match args.first().map(String::as_str) {
        Some("add") => {
            let title = args.get(1).ok_or(TaskError::InvalidTitle(String::new()))?;
            let priority = match args.get(2) {
                Some(p) => p.parse::<u8>().map_err(|_| TaskError::InvalidPriority(0))?,
                None => 3,
            };
            let task = store.add(title, priority)?.clone();
            store.save(&path)?;
            println!(
                "added #{} (priority {}) {}",
                task.id, task.priority, task.title
            );
        }
        Some("list") => {
            if store.list().is_empty() {
                println!("no tasks");
            }
            for t in store.list() {
                println!(
                    "{:>4}  [{}] p{}  {}",
                    t.id,
                    if t.done { "x" } else { " " },
                    t.priority,
                    t.title
                );
            }
        }
        Some("done") => {
            let id = parse_id(args.get(1))?;
            store.complete(id)?;
            store.save(&path)?;
            println!("completed #{id}");
        }
        Some("remove") => {
            let id = parse_id(args.get(1))?;
            let removed = store.remove(id)?;
            store.save(&path)?;
            println!("removed #{} {}", removed.id, removed.title);
        }
        Some("stats") => {
            let total = store.list().len();
            let done = store.list().iter().filter(|t| t.done).count();
            println!("total={total} done={done} pending={}", total - done);
        }
        _ => {
            usage();
            std::process::exit(2);
        }
    }
    Ok(())
}

fn parse_id(arg: Option<&String>) -> Result<u64, TaskError> {
    let s = arg.ok_or(TaskError::NotFound(0))?;
    s.parse::<u64>().map_err(|_| TaskError::NotFound(0))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
