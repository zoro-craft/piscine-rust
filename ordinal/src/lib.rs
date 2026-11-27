pub fn num_to_ordinal(x: u32) -> String {
    let last_num = x.to_string().pop().unwrap();
    let ext = match last_num {
        '1' => "st",
        '2' => "nd",
        '3' => "rd",
        _   => "th"
    };
    return x.to_string() + ext;
}