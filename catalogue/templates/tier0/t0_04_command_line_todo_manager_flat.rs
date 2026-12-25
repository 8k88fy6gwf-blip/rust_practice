//! Project 0.04: Command-Line Todo Manager (Flat File).
//!
//! Manage tasks in memory and serialize/deserialize them as a simple
//! tab-separated flat file format: `<id>\t<done>\t<title>`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Pending,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: usize,
    pub title: String,
    pub status: Status,
}

#[derive(Debug, Default)]
pub struct TodoList {
    tasks: Vec<Task>,
    next_id: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TodoError {
    NotFound(usize),
    EmptyTitle,
    ParseError(String),
}

impl TodoList {
    pub fn new() -> Self {
        todo!()
    }

    /// Add a new pending task and return its assigned id (starting at 1).
    pub fn add(&mut self, title: &str) -> Result<usize, TodoError> {
        let _ = title;
        todo!()
    }

    /// Mark an existing task as done.
    pub fn complete(&mut self, id: usize) -> Result<(), TodoError> {
        let _ = id;
        todo!()
    }

    /// Remove and return a task by id.
    pub fn remove(&mut self, id: usize) -> Result<Task, TodoError> {
        let _ = id;
        todo!()
    }

    /// List all tasks or filter by status when `Some`.
    pub fn list(&self, filter: Option<Status>) -> Vec<&Task> {
        let _ = filter;
        todo!()
    }

    /// Serialize to plain-text lines (`<id>\t<0|1>\t<title>`).
    pub fn serialize(&self) -> String {
        todo!()
    }

    /// Parse tasks from plain-text lines and advance `next_id` past the max id.
    pub fn deserialize(data: &str) -> Result<Self, TodoError> {
        let _ = data;
        todo!()
    }
}
