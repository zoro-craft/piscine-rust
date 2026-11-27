use std::collections::HashSet;
pub fn is_pangram(s: &str) -> bool {
    let mut map:HashSet<char> = HashSet::new();
    for c in s.chars() {
        if c.is_alphabetic() {
            map.insert(c);
        }
    }
    // println!("{:?} {}", map, map.len());
    if map.len() == 26 {
        return true;
    } 
    return false;
}

