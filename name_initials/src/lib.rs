pub fn initials(names: Vec<&str>) -> Vec<String> {
    return names.iter()
    .map(|&name| {
        //split it
        let mut out = String::with_capacity(name.len());
        for word in name.split(' ') {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push(word.chars().nth(0).unwrap());
            out.push('.');
        }
        out
    }).collect();
}
