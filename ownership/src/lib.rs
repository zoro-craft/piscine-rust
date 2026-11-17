pub fn first_subword(mut s: String) -> String {
    let mut newStr = String::new();
    for (i, c) in s.char_indices() {
        if (i == 0) {
            newStr.push(c);
            continue;
        }
        if (c.is_uppercase() || c == '_'){
            break;
        }
        newStr.push(c);
    }
    return newStr;
}