use std::collections::HashMap;
use std::hash::Hash;

pub fn slices_to_map<'a, T: Hash + Eq, U>(
    keys: &'a [T],
    values: &'a [U],
) -> HashMap<&'a T, &'a U> {
    let mut map = HashMap::new();
    let len = keys.len().min(values.len());
    for i in 0..len {
        map.insert(&keys[i], &values[i]);
    }
    map
}
