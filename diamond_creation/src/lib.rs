pub fn get_diamond(c: char) -> Vec<String> {
    let n = (c as u8 - b'A') as usize;
    let width = 2 * n + 1;
    let mut rows = Vec::new();
    for r in 0..width {
        let dist = (r as i64 - n as i64).abs() as usize;
        let k = n - dist;
        let letter = (b'A' + k as u8) as char;
        let mut row = vec![' '; width];
        row[n - k] = letter;
        row[n + k] = letter;
        rows.push(row.into_iter().collect());
    }
    rows
}
