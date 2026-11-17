pub fn initials(names: Vec<&str>) -> Vec<String> {
     names.
    iter()
    .map(|&full_name| {
        full_name.split(' ')
        .map(|word| {
            let first_letter = word.chars().nth(0).unwrap();
             let mut initial = first_letter.to_string();
             initial.push('.');
             return initial;
        }).collect::<Vec<String>>()
        .join(" ")
    
    }).collect()
    }
