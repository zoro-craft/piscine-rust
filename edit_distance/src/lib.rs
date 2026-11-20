pub fn edit_distance(source: &str, target: &str) -> usize {
    if source.is_empty() {
        return target.len();
    }
    if target.is_empty() {
        return source.len();
    }
    if source[..1] == target[..1] {
        return edit_distance(&source[1..], &target[1..]);
    }
    let remove = edit_distance(&source[1..], target);
    let insert = edit_distance(source, &target[1..]);
    let replace = edit_distance(&source[1..], &target[1..]);
    1 + remove.min(insert).min(replace)
}
