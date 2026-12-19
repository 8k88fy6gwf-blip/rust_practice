//! Small task manager library: typed errors, validation, persistence, tests.
//!
//! Demonstrates library/API design + CLI separation for take-home interviews:
//! - `TaskStore` is pure logic and easy to unit test.
//! - `TaskError` is a typed error enum with `Display`, `Error`, `From<io::Error>`.
//! - Persistence uses a tiny escaped line format (`id|priority|done|title`).

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub priority: u8,
    pub done: bool,
}

#[derive(Debug)]
pub enum TaskError {
    Io(io::Error),
    NotFound(u64),
    InvalidTitle(String),
    InvalidPriority(u8),
    CorruptLine { line: usize, detail: String },
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskError::Io(e) => write!(f, "I/O error: {e}"),
            TaskError::NotFound(id) => write!(f, "task {id} not found"),
            TaskError::InvalidTitle(t) => write!(f, "invalid title: {t:?}"),
            TaskError::InvalidPriority(p) => write!(f, "invalid priority {p} (expected 1..=5)"),
            TaskError::CorruptLine { line, detail } => {
                write!(f, "corrupt data on line {line}: {detail}")
            }
        }
    }
}

impl std::error::Error for TaskError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TaskError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for TaskError {
    fn from(e: io::Error) -> Self {
        TaskError::Io(e)
    }
}

#[derive(Debug, Default)]
pub struct TaskStore {
    tasks: Vec<Task>,
    next_id: u64,
}

impl TaskStore {
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add(&mut self, title: &str, priority: u8) -> Result<&Task, TaskError> {
        let title = title.trim();
        if title.is_empty() || title.contains(['|', '\n', '\r']) {
            return Err(TaskError::InvalidTitle(title.to_string()));
        }
        if !(1..=5).contains(&priority) {
            return Err(TaskError::InvalidPriority(priority));
        }
        let id = self.next_id;
        self.next_id += 1;
        self.tasks.push(Task {
            id,
            title: title.to_string(),
            priority,
            done: false,
        });
        Ok(self.tasks.last().expect("just pushed"))
    }

    pub fn list(&self) -> &[Task] {
        &self.tasks
    }

    pub fn complete(&mut self, id: u64) -> Result<(), TaskError> {
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(TaskError::NotFound(id))?;
        task.done = true;
        Ok(())
    }

    pub fn remove(&mut self, id: u64) -> Result<Task, TaskError> {
        let pos = self
            .tasks
            .iter()
            .position(|t| t.id == id)
            .ok_or(TaskError::NotFound(id))?;
        Ok(self.tasks.remove(pos))
    }

    /// Pending tasks sorted by priority (5 first), then id.
    pub fn pending_by_priority(&self) -> Vec<&Task> {
        let mut out: Vec<&Task> = self.tasks.iter().filter(|t| !t.done).collect();
        out.sort_by(|a, b| b.priority.cmp(&a.priority).then(a.id.cmp(&b.id)));
        out
    }

    pub fn save(&self, path: &Path) -> Result<(), TaskError> {
        let mut out = String::new();
        for t in &self.tasks {
            let title = t.title.replace('\\', "\\\\").replace('|', "\\|");
            out.push_str(&format!("{}|{}|{}|{}\n", t.id, t.priority, t.done, title));
        }
        fs::write(path, out)?;
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self, TaskError> {
        let text = fs::read_to_string(path)?;
        let mut store = Self::new();
        let mut max_id = 0u64;
        for (idx, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let mut parts = line.splitn(4, '|');
            let id_s = parts.next().ok_or_else(|| corrupt(idx + 1, "missing id"))?;
            let pri_s = parts
                .next()
                .ok_or_else(|| corrupt(idx + 1, "missing priority"))?;
            let done_s = parts
                .next()
                .ok_or_else(|| corrupt(idx + 1, "missing done flag"))?;
            let title_s = parts
                .next()
                .ok_or_else(|| corrupt(idx + 1, "missing title"))?;
            let id: u64 = id_s.parse().map_err(|_| corrupt(idx + 1, "bad id"))?;
            let priority: u8 = pri_s
                .parse()
                .map_err(|_| corrupt(idx + 1, "bad priority"))?;
            let done: bool = parse_bool(done_s).ok_or_else(|| corrupt(idx + 1, "bad bool"))?;
            max_id = max_id.max(id);
            store.tasks.push(Task {
                id,
                title: title_s.to_string(),
                priority,
                done,
            });
        }
        store.next_id = max_id + 1;
        Ok(store)
    }
}

fn corrupt(line: usize, detail: &str) -> TaskError {
    TaskError::CorruptLine {
        line,
        detail: detail.to_string(),
    }
}

fn parse_bool(s: &str) -> Option<bool> {
    match s {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn add_list_complete_remove() {
        let mut s = TaskStore::new();
        let id1 = s.add("write tests", 3).unwrap().id;
        let id2 = s.add("refactor api", 5).unwrap().id;
        assert_eq!(s.list().len(), 2);
        assert_eq!(s.pending_by_priority()[0].id, id2);
        s.complete(id1).unwrap();
        assert!(s.list()[0].done);
        let removed = s.remove(id1).unwrap();
        assert_eq!(removed.title, "write tests");
        assert!(matches!(s.complete(999), Err(TaskError::NotFound(999))));
        assert!(matches!(
            s.add("bad|title", 3),
            Err(TaskError::InvalidTitle(_))
        ));
        assert!(matches!(s.add("", 3), Err(TaskError::InvalidTitle(_))));
        assert!(matches!(s.add("ok", 9), Err(TaskError::InvalidPriority(9))));
    }

    #[test]
    fn save_load_roundtrip() {
        let mut s = TaskStore::new();
        s.add("first task", 2).unwrap();
        s.add("second task", 4).unwrap();
        s.complete(1).unwrap();
        let path = std::env::temp_dir().join(format!(
            "task_cli_test_{}_{}.txt",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        s.save(&path).unwrap();
        let loaded = TaskStore::load(&path).unwrap();
        let _ = fs::remove_file(&path);
        assert_eq!(loaded.list(), s.list());
        assert_eq!(loaded.next_id, 3);
    }

    #[test]
    fn corrupt_line_reports_line_number() {
        let path = std::env::temp_dir().join(format!(
            "task_cli_corrupt_{}_{}.txt",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::write(&path, "1|3|false|ok\nnot-an-entry\n").unwrap();
        let err = TaskStore::load(&path).unwrap_err();
        let _ = fs::remove_file(&path);
        assert!(matches!(err, TaskError::CorruptLine { line: 2, .. }));
    }
}
