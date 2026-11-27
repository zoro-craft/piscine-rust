const ONES: [&str; 20] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen",
    "nineteen",
];

const TENS: [&str; 10] = [
    "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

fn below_100(n: u64) -> String {
    if n < 20 {
        return ONES[n as usize].to_string();
    }
    let mut words = TENS[(n / 10) as usize].to_string();
    if n % 10 > 0 {
        words = format!("{}-{}", words, ONES[(n % 10) as usize]);
    }
    words
}

fn below_1000(n: u64) -> String {
    let mut words: Vec<String> = Vec::new();
    if n / 100 > 0 {
        words.push(format!("{} hundred", ONES[(n / 100) as usize]));
    }
    if n % 100 > 0 {
        words.push(below_100(n % 100));
    }
    words.join(" ")
}

pub fn spell(n: u64) -> String {
    if n == 0 {
        return "zero".to_string();
    }
    if n == 1_000_000 {
        return "one million".to_string();
    }
    let mut words: Vec<String> = Vec::new();
    if n >= 1000 {
        words.push(below_1000(n / 1000));
        words.push("thousand".to_string());
    }
    if n % 1000 > 0 {
        words.push(below_1000(n % 1000));
    }
    words.join(" ")
}
