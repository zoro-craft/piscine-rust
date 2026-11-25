pub fn stars(n: u32) -> String {
    let num = 2_i32.pow(n);
    let mut new_str = String::new();
    for _ in (1..=num) {
        new_str.push('*');
    }
    return new_str;
}