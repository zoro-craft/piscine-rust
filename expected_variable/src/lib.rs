fn edit_distance(source: &str, target: &str) -> usize {
    let a: Vec<char> = source.chars().collect();
    let b: Vec<char> = target.chars().collect();
    let mut dp = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        dp[i][0] = i;
    }
    for j in 0..=b.len() {
        dp[0][j] = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            dp[i][j] = (dp[i - 1][j] + 1)
                .min(dp[i][j - 1] + 1)
                .min(dp[i - 1][j - 1] + cost);
        }
    }
    dp[a.len()][b.len()]
}

pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
    if compared.is_empty() || !compared.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let compared = compared.to_ascii_lowercase();
    let expected = expected.to_ascii_lowercase();
    let distance = edit_distance(&compared, &expected) as f64;
    let length = expected.chars().count() as f64;
    let alike = ((length - distance) / length * 100.0).round();
    if alike > 50.0 {
        Some(format!("{}%", alike))
    } else {
        None
    }
}
