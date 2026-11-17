pub fn initials(names: Vec<&str>) -> Vec<String> {
    names.iter()
    .map(|&full_name| {
        let mut initial = String::with_capacity(full_name.len());
        for word in full_name.split(' ') {
            if !initial.is_empty() {
                initial.push(' ');
            }
            initial.push(word.chars().nth(0).unwrap());
            initial.push('.');
        }
        initial
    }).collect()
}
