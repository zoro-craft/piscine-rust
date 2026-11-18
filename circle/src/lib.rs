#[derive(Debug, Clone, Copy)]
pub struct Circle {
    pub center: Point,
    pub radius: f64,
}

impl Circle {
    pub fn diameter(&self) -> f64 {
        self.radius * 2.0
    }
    pub fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius.powi(2)
    }
    pub fn intersect(&self, b: Circle) -> bool {
        let d = self.center.distance(b.center);
        let left_range = (self.radius - b.radius).abs();
        let right_range = self.radius + b.radius;
        if d >= left_range && d <= right_range {
            return true;
        }
        return false;
    }
    pub fn new(x: f64, y: f64, r: f64) -> Circle {
        return Circle {
            center: Point(x, y),
            radius: r,
        };
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Point(pub f64, pub f64);

impl Point {
    pub fn distance(&self, b: Point) -> f64 {
        ((b.0 - self.0).powi(2) + (b.1 - self.1).powi(2)).sqrt()
    }
}
