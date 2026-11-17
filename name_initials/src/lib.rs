pub fn initials(names: Vec<&str>) -> Vec<String> {
    return names.into_iter()
    .map(|&name| {
        //split it
        name
        .split(' ')
        .map(|word| {
            let mut piece = word.chars().nth(0).unwrap().to_string();
             piece.push('.');
             piece
        }).collect::<Vec<String>>().join(" ")
    }).collect();
}
