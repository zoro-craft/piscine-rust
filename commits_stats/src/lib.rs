use chrono::Datelike;
use std::collections::HashMap;

pub fn commits_per_week(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for commit in data.members() {
        let date = commit["commit"]["author"]["date"].as_str().unwrap_or("");
        if let Ok(date) = chrono::DateTime::parse_from_rfc3339(date) {
            let week = date.iso_week();
            let key = format!("{}-W{}", week.year(), week.week());
            *counts.entry(key).or_insert(0) += 1;
        }
    }
    counts
}

pub fn commits_per_author(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for commit in data.members() {
        if let Some(login) = commit["author"]["login"].as_str() {
            *counts.entry(login.to_string()).or_insert(0) += 1;
        }
    }
    counts
}
