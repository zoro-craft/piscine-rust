const GRAVITY: f64 = 9.8;

#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThrowObject {
    pub init_position: Object,
    pub init_velocity: Object,
    pub actual_position: Object,
    pub actual_velocity: Object,
    pub time: f32,
}

impl ThrowObject {
    pub fn new(init_position: Object, init_velocity: Object) -> ThrowObject {
        ThrowObject {
            actual_position: init_position.clone(),
            actual_velocity: init_velocity.clone(),
            init_position,
            init_velocity,
            time: 0.0,
        }
    }
}

impl Iterator for ThrowObject {
    type Item = ThrowObject;

    fn next(&mut self) -> Option<Self::Item> {
        if self.actual_position.y <= 0.0 {
            return None;
        }

        let time = self.time as f64 + 1.0;
        let x = self.init_position.x as f64 + self.init_velocity.x as f64 * time;
        let y = self.init_position.y as f64 + self.init_velocity.y as f64 * time
            - GRAVITY * time * time / 2.0;

        if y <= 0.0 {
            return None;
        }

        self.time = time as f32;
        self.actual_position = Object {
            x: x as f32,
            y: y as f32,
        };
        self.actual_velocity = Object {
            x: self.init_velocity.x,
            y: (self.init_velocity.y as f64 - GRAVITY * time) as f32,
        };

        Some(self.clone())
    }
}
