use std::collections::HashMap;

pub fn mean(list: &[i32]) -> f64 {
    let mut total = 0;
    for &n in list {
        total += n;
    }
    total as f64 / list.len() as f64
}

pub fn median(list: &[i32]) -> i32 {
    let mut sorted = list.to_vec();
    sorted.sort();
    let n = sorted.len();
    if n % 2 == 1 {
        sorted[n / 2]
    } else {
        (sorted[n / 2 - 1] + sorted[n / 2]) / 2
    }
}

pub fn mode(list: &[i32]) -> i32 {
    let mut counts = HashMap::new();
    for &n in list {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut best = 0;
    let mut best_count = 0;
    for (&value, &count) in counts.iter() {
        if count > best_count {
            best = value;
            best_count = count;
        }
    }
    best
}
