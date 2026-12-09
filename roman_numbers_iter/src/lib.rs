use crate::RomanDigit::*;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RomanDigit {
    Nulla,
    I,
    V,
    X,
    L,
    C,
    D,
    M,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RomanNumber(pub Vec<RomanDigit>);

impl From<u32> for RomanNumber {
    fn from(value: u32) -> Self {
        if value == 0 {
            return RomanNumber(vec![Nulla]);
        }

        let mut digits = Vec::new();
        let mut rest = value;
        let table = [
            (1000, "M"),
            (900, "CM"),
            (500, "D"),
            (400, "CD"),
            (100, "C"),
            (90, "XC"),
            (50, "L"),
            (40, "XL"),
            (10, "X"),
            (9, "IX"),
            (5, "V"),
            (4, "IV"),
            (1, "I"),
        ];
        for (number, roman) in table {
            while rest >= number {
                rest -= number;
                for c in roman.chars() {
                    digits.push(match c {
                        'I' => I,
                        'V' => V,
                        'X' => X,
                        'L' => L,
                        'C' => C,
                        'D' => D,
                        _ => M,
                    });
                }
            }
        }
        RomanNumber(digits)
    }
}

fn value(digit: RomanDigit) -> u32 {
    match digit {
        Nulla => 0,
        I => 1,
        V => 5,
        X => 10,
        L => 50,
        C => 100,
        D => 500,
        M => 1000,
    }
}

fn to_u32(digits: &[RomanDigit]) -> u32 {
    let mut total = 0;
    let mut i = 0;
    while i < digits.len() {
        let current = value(digits[i]);
        if i + 1 < digits.len() && current < value(digits[i + 1]) {
            total += value(digits[i + 1]) - current;
            i += 2;
        } else {
            total += current;
            i += 1;
        }
    }
    total
}

impl Iterator for RomanNumber {
    type Item = RomanNumber;

    fn next(&mut self) -> Option<Self::Item> {
        *self = RomanNumber::from(to_u32(&self.0) + 1);
        Some(self.clone())
    }
}
