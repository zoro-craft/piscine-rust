pub fn scytale_cipher(message: &str, i: usize) -> String {
    if i == 0 {
        return String::new();
    }
    let chars: Vec<char> = message.chars().collect();
    let rows = (chars.len() + i - 1) / i;
    let mut result = String::new();
    for col in 0..i {
        for row in 0..rows {
            let index = row * i + col;
            if index < chars.len() {
                result.push(chars[index]);
            } else {
                result.push(' ');
            }
        }
    }
    result.trim_end().to_string()
}
