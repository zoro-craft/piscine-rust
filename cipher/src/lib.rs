#[derive(Debug, PartialEq)]
pub struct CipherError {
    pub expected: String,
}

fn mirror(c: char) -> char {
    if c.is_ascii_lowercase() {
        (b'z' - (c as u8 - b'a')) as char
    } else if c.is_ascii_uppercase() {
        (b'Z' - (c as u8 - b'A')) as char
    } else {
        c
    }
}

pub fn cipher(original: &str, ciphered: &str) -> Result<(), CipherError> {
    let mut expected = String::new();
    for c in original.chars() {
        expected.push(mirror(c));
    }
    if expected == ciphered {
        return Ok(());
    }
    Err(CipherError { expected })
}
