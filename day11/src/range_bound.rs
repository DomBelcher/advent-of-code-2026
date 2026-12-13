use std::{
    fmt::Display,
    ops::{Add, Sub},
};

#[derive(PartialEq, Eq, Hash, Clone)]
pub enum RangeBoundType {
    Open,
    Closed,
}

#[derive(PartialEq, Eq, Hash, Clone)]
pub enum RangeBound {
    Open(i64),
    Closed(i64),
}

impl RangeBound {
    pub fn value(&self) -> i64 {
        return match self {
            RangeBound::Closed(value) => *value,
            RangeBound::Open(value) => *value,
        };
    }

    pub fn start_char(&self) -> char {
        return match self {
            RangeBound::Closed(_) => '[',
            RangeBound::Open(_) => '(',
        };
    }

    pub fn end_char(&self) -> char {
        return match self {
            RangeBound::Closed(_) => ']',
            RangeBound::Open(_) => ')',
        };
    }

    pub fn bound_type(&self) -> RangeBoundType {
        return match self {
            RangeBound::Closed(_) => RangeBoundType::Closed,
            RangeBound::Open(_) => RangeBoundType::Open,
        };
    }
}

impl Display for RangeBound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return write!(f, "{}", self.value());
    }
}

impl Add<i64> for RangeBound {
    type Output = RangeBound;

    fn add(self, rhs: i64) -> Self::Output {
        return match self {
            RangeBound::Closed(value) => RangeBound::Closed(value + rhs),
            RangeBound::Open(value) => RangeBound::Open(value + rhs),
        };
    }
}

impl Sub<i64> for &RangeBound {
    type Output = RangeBound;

    fn sub(self, rhs: i64) -> Self::Output {
        return match self {
            RangeBound::Closed(value) => RangeBound::Closed(value - rhs),
            RangeBound::Open(value) => RangeBound::Open(value - rhs),
        };
    }
}

impl Sub<i64> for RangeBound {
    type Output = RangeBound;

    fn sub(self, rhs: i64) -> Self::Output {
        return &self - rhs;
    }
}

impl Sub<&RangeBound> for i64 {
    type Output = RangeBound;

    fn sub(self, rhs: &RangeBound) -> Self::Output {
        return match rhs {
            RangeBound::Closed(value) => RangeBound::Closed(self - value),
            RangeBound::Open(value) => RangeBound::Open(self - value),
        };
    }
}
