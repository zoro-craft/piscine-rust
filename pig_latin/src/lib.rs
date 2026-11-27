pub fn pig_latin(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut first_vowel = chars.len();
    for (i, c) in chars.iter().enumerate() {
        if "aeiou".contains(*c) {
            first_vowel = i;
            break;
        }
    }
    let head: String = chars[..first_vowel].iter().collect();
    let rest: String = chars[first_vowel..].iter().collect();
    if head.len() >= 2 && head.ends_with('q') && rest.starts_with('u') {
        return format!("{}{}{}ay", &rest[1..], head, "u");
    }
    format!("{}{}ay", rest, head)
}
