use core::num;

pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    let s1 = c as f64;
    (c, s1.exp(), s1.abs().ln())
}

pub fn str_function(a: String) -> (String, String) {
    let mut vec = Vec::new();
    let s = a.split_whitespace().enumerate();
    for (i, c) in s {
        let mut num = c.parse::<f64>().unwrap();
        num = num.exp();
        let new_char= num.to_string();
        vec.push(new_char);
    }
    return (a, vec.join(" "))
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let new = b.iter().map(|&e| {
        let parsed = e as f64;
        return parsed.abs().ln();
    }).collect::<Vec<f64>>();
    return (b, new)
}