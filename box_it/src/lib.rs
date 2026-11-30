pub fn parse_into_boxed(s: String) -> Vec<Box<u32>> {
    let vec_of_nums: Vec<&str> = s.split_whitespace().collect();
    let mut new_vec: Vec<Box<u32>> = Vec::new();
    let mut new_str = String::new();
    for e in vec_of_nums {
        new_str = e.to_owned();
        let last = new_str.chars().count() - 1;
        match new_str.chars().nth(last) {
            Some(v) => {
                if v == 'k' {
                    new_str.pop();
                    let new_num = new_str.parse::<f32>().unwrap();
                    new_vec.push(Box::new((new_num * 1000.0) as u32));
                } else {
                    let new_num = new_str.parse::<f32>().unwrap();
                    new_vec.push(Box::new(new_num as u32));
                }
            },
            None => {}
        }
    }
    return new_vec;
}

pub fn into_unboxed(a: Vec<Box<u32>>) -> Vec<u32> {
    let mut new_vec = Vec::new();
    for e in a {
        new_vec.push(*e);
    }
    return  new_vec;
}
