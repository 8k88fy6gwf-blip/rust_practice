//! Project 0.04: Command-Line Todo Manager (Flat File) — Reference Solution.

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
        Self {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add(&mut self, title: &str) -> Result<usize, TodoError> {
        let clean = title.trim();
        if clean.is_empty() {
            return Err(TodoError::EmptyTitle);
        }
        if self.next_id == 0 {
            self.next_id = 1;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.tasks.push(Task {
            id,
            title: clean.replace(['\t', '\n', '\r'], " "),
            status: Status::Pending,
        });
        Ok(id)
    }

    pub fn complete(&mut self, id: usize) -> Result<(), TodoError> {
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(TodoError::NotFound(id))?;
        task.status = Status::Done;
        Ok(())
    }

    pub fn remove(&mut self, id: usize) -> Result<Task, TodoError> {
        let pos = self
            .tasks
            .iter()
            .position(|t| t.id == id)
            .ok_or(TodoError::NotFound(id))?;
        Ok(self.tasks.remove(pos))
    }

    pub fn list(&self, filter: Option<Status>) -> Vec<&Task> {
        self.tasks
            .iter()
            .filter(|t| match &filter {
                Some(status) => &t.status == status,
                None => true,
            })
            .collect()
    }

    pub fn serialize(&self) -> String {
        let mut out = String::new();
        for task in &self.tasks {
            let flag = match task.status {
                Status::Pending => '0',
                Status::Done => '1',
            };
            out.push_str(&format!("{}\t{}\t{}\n", task.id, flag, task.title));
        }
        out
    }

    pub fn deserialize(data: &str) -> Result<Self, TodoError> {
        let mut list = Self::new();
        for line in data.lines() {
            if line.trim().is_empty() {
                continue;
            }
            let mut parts = line.splitn(3, '\t');
            let id_s = parts
                .next()
                .ok_or_else(|| TodoError::ParseError(line.to_string()))?;
            let flag_s = parts
                .next()
                .ok_or_else(|| TodoError::ParseError(line.to_string()))?;
            let title = parts
                .next()
                .ok_or_else(|| TodoError::ParseError(line.to_string()))?;
            let id: usize = id_s
                .parse()
                .map_err(|_| TodoError::ParseError(line.to_string()))?;
            let status = match flag_s {
                "0" => Status::Pending,
                "1" => Status::Done,
                _ => return Err(TodoError::ParseError(line.to_string())),
            };
            list.tasks.push(Task {
                id,
                title: title.to_string(),
                status,
            });
            if id >= list.next_id {
                list.next_id = id + 1;
            }
        }
        Ok(list)
    }
}
