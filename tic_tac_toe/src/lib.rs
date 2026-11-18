pub fn tic_tac_toe(table: [[char; 3]; 3]) -> String {
    if wins('O', table) {
        return "player O won".to_string();
    }
    if wins('X', table) {
        return "player X won".to_string();
    }
    "tie".to_string()
}

pub fn wins(player: char, table: [[char; 3]; 3]) -> bool {
    diagonals(player, table) || horizontal(player, table) || vertical(player, table)
}

fn line_won(player: char, a: char, b: char, c: char) -> bool {
    a == player && b == player && c == player
}

pub fn diagonals(player: char, table: [[char; 3]; 3]) -> bool {
    line_won(player, table[0][0], table[1][1], table[2][2])
        || line_won(player, table[0][2], table[1][1], table[2][0])
}

pub fn horizontal(player: char, table: [[char; 3]; 3]) -> bool {
    for row in table {
        if line_won(player, row[0], row[1], row[2]) {
            return true;
        }
    }
    false
}

pub fn vertical(player: char, table: [[char; 3]; 3]) -> bool {
    for i in 0..3 {
        if line_won(player, table[0][i], table[1][i], table[2][i]) {
            return true;
        }
    }
    false
}
