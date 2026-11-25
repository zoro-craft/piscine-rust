pub fn score(s: &str) -> u64 {
    let mut total = 0;
    let value_1 = ['A', 'E', 'I', 'O', 'U', 'L', 'N', 'R', 'S', 'T'];
    let value_2 = ['D', 'G'];
    let value_3 = ['B', 'C', 'M', 'P'];
    let value_4 = ['F', 'H', 'V', 'W', 'Y'];
    let value_5 = ['K'];
    let value_8 = ['J', 'X'];
    let value_10 = ['Q', 'Z'];
    for i in s.chars(){
        if i.is_alphabetic() {
            let new_char = i.to_ascii_uppercase();
            if value_1.contains(&new_char) {
                total+=1;
            }
            else if value_2.contains(&new_char) {
                total+=2;
            }
            else if value_3.contains(&new_char) {
                total+=3;
            }
            else if value_4.contains(&new_char) {
                total+=4;
            }
            else if value_5.contains(&new_char) {
                total+=5;
            }
            else if value_8.contains(&new_char) {
                total+=8;
            }
            else if value_10.contains(&new_char) {
                total+=10;
            }
        }
    }
    return total;
}