pub fn search(array: &[i32], key: i32) -> Option<usize> {
    let mut new_key = 99999999;
    for (i, v) in array.iter().enumerate() {
        if v == &key {
            new_key = i;
        }
    }
    return match new_key {
        99999999 => None,
        _ => Some(new_key as usize),
    };
}