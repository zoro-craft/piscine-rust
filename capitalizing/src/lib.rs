pub fn capitalize_first(input: &str) -> String {
    let mut vec: Vec<char> = input.chars().collect();
    if !vec.is_empty() && vec[0].is_lowercase() {
        vec[0] = vec[0].to_ascii_uppercase();
    }
    let new_str: String = vec.iter().collect();
    new_str
}

pub fn title_case(input: &str) -> String {
    let mut result = String::new();
    let mut word_start = true;
    for c in input.chars() {
        if word_start {
            result.push(c.to_ascii_uppercase());
        } else {
            result.push(c);
        }
        word_start = c.is_whitespace();
    }
    result
}

pub fn change_case(input: &str) -> String {
    let words = input.split_whitespace();
    let mut new_words = Vec::new();
    for word in words {
        let mut new_word = String::new();
        for c in word.chars() {
            if c.is_lowercase() {
                new_word.push(c.to_ascii_uppercase())
            } else if c.is_uppercase() {
                new_word.push(c.to_ascii_lowercase())
            } else {
                new_word.push(c)
            }
        }
        new_words.push(new_word);
    }
    new_words.join(" ")
}