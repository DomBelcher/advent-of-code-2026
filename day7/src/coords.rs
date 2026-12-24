use std::ops::{Add, Div, Neg, Sub};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Coords {
    pub x: i32,
    pub y: i32,
}

impl Coords {
    pub fn new(x: i32, y: i32) -> Coords {
        return Coords { x, y };
    }
}

impl TryFrom<&str> for Coords {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let coord_parts = value.split(',').collect::<Vec<&str>>();
        if coord_parts.len() != 2 {
            return Err(());
        }
        let x = i32::from_str_radix(coord_parts[0], 10);
        let y = i32::from_str_radix(coord_parts[1], 10);

        if x.is_err() || y.is_err() {
            return Err(());
        }
        let coords = Coords::new(x.expect("is not error"), y.expect("is not error"));
        return Ok(coords);
    }
}

impl Add for Coords {
    type Output = Coords;

    fn add(self, rhs: Self) -> Self::Output {
        return Coords {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        };
    }
}

impl Add for &Coords {
    type Output = Coords;

    fn add(self, rhs: Self) -> Self::Output {
        return Coords {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        };
    }
}

impl Div<i32> for Coords {
    type Output = Coords;
    fn div(self, rhs: i32) -> Self::Output {
        return Coords {
            x: self.x / rhs,
            y: self.y / rhs,
        };
    }
}

impl Neg for Coords {
    type Output = Coords;
    fn neg(self) -> Self::Output {
        return -&self;
    }
}

impl Neg for &Coords {
    type Output = Coords;

    fn neg(self) -> Self::Output {
        return Coords {
            x: -self.x,
            y: -self.y,
        };
    }
}

impl Sub for Coords {
    type Output = Coords;

    fn sub(self, rhs: Self) -> Self::Output {
        return Coords {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        };
    }
}

impl Sub for &Coords {
    type Output = Coords;

    fn sub(self, rhs: Self) -> Self::Output {
        return Coords {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        };
    }
}
