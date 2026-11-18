pub fn arrange_phrase(phrase: &str) -> String {
    let mut slots = vec![String::new(); phrase.split_whitespace().count()];
    let mut temp_str = String::new();
    let mut temp_num = String::new();

    for word in phrase.split_whitespace() {
        temp_str.clear();
        temp_num.clear();
        for char in word.chars() {
            if char.is_alphabetic() {
                temp_str.push(char);
            } else {
                temp_num.push(char);
            }
        }
        let mut index = 0;
        atoi(&temp_num, &mut index);
        slots[index as usize - 1] = temp_str.clone();
    }
    slots.join(" ")
}

fn atoi(str: &str, num: &mut u32) -> () {
    for char in str.chars() {
        *num = *num * 10 + char.to_digit(10).unwrap();
    }
}
