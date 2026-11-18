pub fn arrange_phrase(phrase: &str) -> String {
    let words: Vec<&str> = phrase.split_whitespace().collect();
    let mut slots = vec![String::new(); words.len()];

    for word in words {
        let mut index = 0;
        let mut temp_str = String::new();
        let mut temp_num = String::new();
        for char in word.chars() {
            if char.is_alphabetic() {
                temp_str.push(char);
            } else {
                temp_num.push(char);
            }
        }
        atoi(&temp_num, &mut index);
        slots[index as usize - 1] = temp_str;
    }
    return slots.join(" ");
}

fn atoi(str: &str, num: &mut u32) -> () {
    for char in str.chars() {
        *num = *num * 10 + char.to_digit(10).unwrap();
    }
}
