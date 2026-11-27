pub fn num_to_ordinal(x: u32) -> String {
    let last_num = x.to_string().pop().unwrap();
    let ext = match (x % 100, last_num) {
        (11..=13, _) => "th",
        (_, '1') => "st",
        (_, '2') => "nd",
        (_, '3') => "rd",
        _ => "th"
    };
    return x.to_string() + ext;
}