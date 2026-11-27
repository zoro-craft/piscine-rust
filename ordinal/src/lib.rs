pub fn num_to_ordinal(x: u32) -> String {
    let ext = match x {
        1 => "st",
        2 => "nd",
        _ => "th"
    };
    return x.to_string() + ext;
}