use std::collections::HashMap;

pub fn is_permutation(s1: &str, s2: &str) -> bool {
    let mut counts1 = HashMap::new();
    for c in s1.chars() {
        *counts1.entry(c).or_insert(0) += 1;
    }

    let mut counts2 = HashMap::new();
    for c in s2.chars() {
        *counts2.entry(c).or_insert(0) += 1;
    }

    counts1 == counts2
}
