mod err;

pub use err::{ParseErr, ReadErr};
use std::error::Error;

#[derive(Debug, Eq, PartialEq)]
pub struct Task {
    pub id: u32,
    pub description: String,
    pub level: u32,
}

#[derive(Debug, Eq, PartialEq)]
pub struct TodoList {
    pub title: String,
    pub tasks: Vec<Task>,
}

impl TodoList {
    pub fn get_todo(path: &str) -> Result<TodoList, Box<dyn Error>> {
        let content = std::fs::read_to_string(path).map_err(|e| ReadErr { child_err: Box::new(e) })?;
        let value = json::parse(&content).map_err(|e| ParseErr::Malformed(Box::new(e)))?;
        if value["tasks"].is_empty() {
            return Err(Box::new(ParseErr::Empty));
        }
        let mut tasks = Vec::new();
        for item in value["tasks"].members() {
            tasks.push(Task {
                id: item["id"].as_u32().unwrap(),
                description: item["description"].as_str().unwrap().to_string(),
                level: item["level"].as_u32().unwrap(),
            });
        }
        Ok(TodoList {
            title: value["title"].as_str().unwrap().to_string(),
            tasks,
        })
    }
}
