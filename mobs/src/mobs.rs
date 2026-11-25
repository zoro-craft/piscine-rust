use std::collections::{HashMap, HashSet};

pub mod boss;
pub mod member;

pub use boss::Boss;
pub use member::{Member, Role};

#[derive(Debug, PartialEq)]
pub struct Mob {
    pub name: String,
    pub boss: Boss,
    pub members: HashMap<String, Member>,
    pub cities: HashSet<String>,
    pub wealth: u64,
}

impl Mob {
    pub fn recruit(&mut self, (name, age): (&str, u32)) {
        self.members.insert(
            name.to_string(),
            Member {
                role: Role::Associate,
                age,
            },
        );
    }

    fn power(&self) -> u32 {
        let mut total = 0;
        for member in self.members.values() {
            total += match member.role {
                Role::Underboss => 4,
                Role::Caporegime => 3,
                Role::Soldier => 2,
                Role::Associate => 1,
            };
        }
        total
    }

    fn remove_youngest(&mut self) {
        let mut youngest = u32::MAX;
        for member in self.members.values() {
            if member.age < youngest {
                youngest = member.age;
            }
        }
        let mut doomed = Vec::new();
        for (name, member) in self.members.iter() {
            if member.age == youngest {
                doomed.push(name.clone());
            }
        }
        for name in doomed {
            self.members.remove(&name);
        }
    }

    fn take_all(&mut self, loser: &mut Mob) {
        self.cities.extend(loser.cities.drain());
        self.wealth += loser.wealth;
        loser.wealth = 0;
    }

    pub fn attack(&mut self, other: &mut Mob) {
        if self.power() <= other.power() {
            self.remove_youngest();
            if self.members.is_empty() {
                other.take_all(self);
            }
        } else {
            other.remove_youngest();
            if other.members.is_empty() {
                self.take_all(other);
            }
        }
    }

    pub fn steal(&mut self, target: &mut Mob, amount: u64) {
        let stolen = std::cmp::min(amount, target.wealth);
        target.wealth -= stolen;
        self.wealth += stolen;
    }

    pub fn conquer_city(&mut self, others: &[&Mob], city: String) {
        for mob in others {
            if mob.cities.contains(&city) {
                return;
            }
        }
        self.cities.insert(city);
    }
}
