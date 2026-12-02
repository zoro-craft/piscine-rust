use std::{fmt, str::FromStr};

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum Antigen {
    A,
    AB,
    B,
    O,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum RhFactor {
    Positive,
    Negative,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub struct BloodType {
    pub antigen: Antigen,
    pub rh_factor: RhFactor,
}

impl FromStr for BloodType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (antigen, sign) = s.split_at(s.len().saturating_sub(1));
        let antigen = match antigen {
            "A" => Antigen::A,
            "AB" => Antigen::AB,
            "B" => Antigen::B,
            "O" => Antigen::O,
            _ => return Err(()),
        };
        let rh_factor = match sign {
            "+" => RhFactor::Positive,
            "-" => RhFactor::Negative,
            _ => return Err(()),
        };
        Ok(BloodType { antigen, rh_factor })
    }
}

impl fmt::Debug for BloodType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let antigen = match self.antigen {
            Antigen::A => "A",
            Antigen::AB => "AB",
            Antigen::B => "B",
            Antigen::O => "O",
        };
        let sign = match self.rh_factor {
            RhFactor::Positive => "+",
            RhFactor::Negative => "-",
        };
        write!(f, "{}{}", antigen, sign)
    }
}

impl BloodType {
    pub fn can_receive_from(self, other: Self) -> bool {
        let antigen_ok = match self.antigen {
            Antigen::A => other.antigen == Antigen::A || other.antigen == Antigen::O,
            Antigen::B => other.antigen == Antigen::B || other.antigen == Antigen::O,
            Antigen::AB => true,
            Antigen::O => other.antigen == Antigen::O,
        };
        let rh_ok = self.rh_factor == RhFactor::Positive || other.rh_factor == RhFactor::Negative;
        antigen_ok && rh_ok
    }

    pub fn donors(self) -> Vec<Self> {
        let mut result = Vec::new();
        for blood_type in all_types() {
            if self.can_receive_from(blood_type) {
                result.push(blood_type);
            }
        }
        result
    }

    pub fn recipients(self) -> Vec<Self> {
        let mut result = Vec::new();
        for blood_type in all_types() {
            if blood_type.can_receive_from(self) {
                result.push(blood_type);
            }
        }
        result
    }
}

fn all_types() -> Vec<BloodType> {
    let mut result = Vec::new();
    for antigen in [Antigen::A, Antigen::AB, Antigen::B, Antigen::O] {
        for rh_factor in [RhFactor::Positive, RhFactor::Negative] {
            result.push(BloodType { antigen, rh_factor });
        }
    }
    result
}
