pub fn talking(text: &str) -> &str {
    if text.trim().is_empty() {
        return "Just say something!";
    }
    let yelling = text.chars().any(|c| c.is_alphabetic()) && !text.chars().any(|c| c.is_lowercase());
    let question = text.trim_end().ends_with('?');
    if yelling && question {
        return "Quiet, I am thinking!";
    }
    if yelling {
        return "There is no need to yell, calm down!";
    }
    if question {
        return "Sure.";
    }
    "Interesting"
}
