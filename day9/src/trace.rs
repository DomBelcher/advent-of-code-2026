use std::fmt::Display;

const OBSTRUCTION: char = '#';
const DAMAGED: char = '.';
const HORIZONTAL: char = '-';
const VERTICAL: char = '|';

const CORNER_RD: char = 'F';
const CORNER_LD: char = '7';
const CORNER_RU: char = 'L';
const CORNER_LU: char = 'J';

#[derive(PartialEq, Eq, Clone, Hash, Debug)]
pub enum Trace {
    Obstruction,
    Damaged,
    Horizontal,
    Vertical,
    RightDown,
    LeftDown,
    RightUp,
    LeftUp,
}

impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Trace::Damaged => DAMAGED,
            Trace::Horizontal => HORIZONTAL,
            Trace::Vertical => VERTICAL,
            Trace::Obstruction => OBSTRUCTION,
            Trace::LeftDown => CORNER_LD,
            Trace::LeftUp => CORNER_LU,
            Trace::RightDown => CORNER_RD,
            Trace::RightUp => CORNER_RU,
        };
        write!(f, "{}", c)
    }
}

impl TryFrom<char> for Trace {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        return match value {
            OBSTRUCTION => Ok(Trace::Obstruction),
            DAMAGED => Ok(Trace::Damaged),
            HORIZONTAL => Ok(Trace::Horizontal),
            VERTICAL => Ok(Trace::Vertical),
            CORNER_LD => Ok(Trace::LeftDown),
            CORNER_LU => Ok(Trace::LeftUp),
            CORNER_RD => Ok(Trace::RightDown),
            CORNER_RU => Ok(Trace::RightUp),
            _ => Err(()),
        };
    }
}

impl Trace {
    pub fn tile_cost(&self) -> Option<i32> {
        return match self {
            Trace::Damaged => None,
            Trace::Obstruction => None,
            Trace::Vertical => Some(2),
            Trace::Horizontal => Some(3),
            Trace::RightDown => Some(5), // F
            Trace::LeftDown => Some(7),  // 7
            Trace::RightUp => Some(11),  // L
            Trace::LeftUp => Some(13),   // J
        };
    }
    // pub fn step(&self) -> Option<(i32, i32)> {
    //     return match self {
    //         Trace::Damaged => None,
    //         Trace::Horizontal => Some((0, 1)),
    //         Trace::Vertical => Some((1, 0)),
    //         Trace::Obstruction => None,
    //         Trace::LeftDown => (())
    //     };
    // }
}
