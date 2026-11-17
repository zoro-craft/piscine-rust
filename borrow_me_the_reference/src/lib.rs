pub fn delete_and_backspace(s: &mut String) {
    let mut res = String::new();
    let mut skip = 0;

    for c in s.chars() {
        if c == '-' {
            res.pop();
        } else if c == '+' {
            skip += 1;
        } else if skip > 0 {
            skip -= 1;
        } else {
            res.push(c);
        }
    }

    *s = res;
}

pub fn do_operations(v: &mut [String]) {
    for eq in v.iter_mut() {
        if let Some((left, right)) = eq.split_once('+') {
            let a: i32 = left.parse().unwrap();
            let b: i32 = right.parse().unwrap();
            *eq = (a + b).to_string();
        } else if let Some((left, right)) = eq.split_once('-') {
            let a: i32 = left.parse().unwrap();
            let b: i32 = right.parse().unwrap();
            *eq = (a - b).to_string();
        }
    }
}