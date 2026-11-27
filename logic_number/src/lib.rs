pub fn number_logic(num: u32) -> bool {
    let digits = num.to_string();
    let count = digits.len() as u32;
    let mut sum: u64 = 0;
    for c in digits.chars() {
        let d = c.to_digit(10).unwrap() as u64;
        sum += d.pow(count);
    }
    sum == num as u64
}
