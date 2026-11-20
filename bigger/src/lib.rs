use std::collections::HashMap;

pub fn bigger(h: HashMap<&str, i32>) -> i32 {
    let mut biggest = i32::MIN;
    for &value in h.values() {
        if value > biggest {
            biggest = value;
        }
    }
    biggest
}
