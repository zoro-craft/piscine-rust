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
