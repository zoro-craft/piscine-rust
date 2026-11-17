pub fn first_subword(mut s: String) -> String {
    let mut new_str = String::new();
    for (i, c) in s.char_indices() {
        if i == 0 {
            new_str.push(c);
            continue;
        }
        if c.is_uppercase() || c == '_'{
            break;
        }
        new_str.push(c);
    }
     s = new_str;
    return s;
}