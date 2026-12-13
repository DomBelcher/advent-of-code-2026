use std::{
    fmt::Debug,
    ops::{Add, Bound, Sub},
};

use crate::range_bound::{RangeBound, RangeBoundType};

// would be good to expand upon this at some point so it actually works for all cases
// right now it only works for [start, end)

// impl RangeBound {
//     fn where_greater_than(value: i64) ->
// }

// pub trait Bound<D: Ord> {
//     fn limit(&self) -> D;
//     fn size_between<Other: Bound<D>>(&self, other: Other) -> D;

//     fn above(&self, value: D) -> bool;
//     fn below(&self, value: D) -> bool;
// }

// pub struct OpenBound {
//     limit: i64,
// }
// impl Bound<i64> for OpenBound {
//     fn limit(&self) -> i64 {
//         return self.limit;
//     }
//     fn above(&self, value: i64) -> bool {
//         return self.limit < value;
//     }
//     fn below(&self, value: i64) -> bool {
//         return value < self.limit;
//     }
//     fn size_between<Other: Bound<i64>>(&self, other: Other) -> i64 {

//     }
// }

// closed range (for now)
#[derive(PartialEq, Eq, Hash, Clone)]
pub struct Range {
    // start_bound: RangeBound,
    // end_bound: RangeBound,
    pub start: RangeBound,
    pub end: RangeBound,
}

impl Range {
    fn bound_types(&self) -> (RangeBoundType, RangeBoundType) {
        return (self.start.bound_type(), self.end.bound_type());
    }

    pub fn is_default(&self) -> bool {
        return self.bound_types() == (RangeBoundType::Closed, RangeBoundType::Open);
    }
}

// range(1, 1000)
// range.where_greater_than(500) -> range(501, 1000)

impl Range {
    pub fn of(value: i64) -> Range {
        return Range::new(value, value + 1);
    }

    pub fn new(start: i64, end: i64) -> Range {
        return Range {
            // start_bound: RangeBound::Closed,
            // end_bound: RangeBound::Open,
            start: RangeBound::Closed(start),
            end: RangeBound::Open(end),
        };
    }

    pub fn as_default(&self) -> Range {
        let start = match self.start {
            RangeBound::Closed(value) => RangeBound::Closed(value),
            RangeBound::Open(value) => RangeBound::Closed(value + 1),
        };
        let end = match self.end {
            RangeBound::Closed(value) => RangeBound::Open(value + 1),
            RangeBound::Open(value) => RangeBound::Open(value),
        };
        return Range { start, end };
    }

    pub fn size(&self) -> i64 {
        let default = self.as_default();
        return default.end.value() - default.start.value();
    }

    // [0, 2) > 2 -> {0, 1} > 2 -> None
    // [0, 3) > 2 -> {0, 1, 2} > 2 -> None
    // [0, 4) > 2 -> {0, 1, 2, 3} > 2 -> {3} -> [3, 4)
    pub fn where_greater_than(&self, rhs: i64) -> Option<Range> {
        let default = self.as_default();
        if default.end.value() <= rhs + 1 {
            return None;
        }
        let new_start = i64::max(default.start.value(), rhs + 1);
        return Some(Range {
            start: RangeBound::Closed(new_start),
            end: default.end,
        });
    }

    // [0, 2); 2 -> {0, 1}; 2 -> None
    // [0, 3); 2 -> {0, 1, 2}; 2 -> {2} -> [2, 3)
    pub fn where_greater_than_or_eq(&self, rhs: i64) -> Option<Range> {
        let default = self.as_default();
        if default.end.value() <= rhs {
            return None;
        }
        let new_start = i64::max(default.start.value(), rhs);
        return Some(Range {
            start: RangeBound::Closed(new_start),
            end: default.end,
        });
    }

    // [0, 2) < 2 -> {0, 1} < 2 -> {0, 1}
    // [0, 2) < 1 -> {0, 1} < 1 -> {0} -> [0, 1)
    // [0, 2) < 0 -> {0, 1} < 0 -> None
    pub fn where_less_than(&self, rhs: i64) -> Option<Range> {
        let default = self.as_default();
        if rhs <= default.start.value() {
            return None;
        }
        let new_end = i64::min(default.end.value(), rhs);

        return Some(Range {
            start: default.start,
            end: RangeBound::Open(new_end),
        });
    }

    // [0, 2) <= 2 -> {0, 1} <= 2 -> {0, 1}
    // [0, 2) <= 1 -> {0, 1} <= 1 -> {0, 1} -> [0, 2)
    // [0, 2) <= 0 -> {0, 1} <= 0 -> {0} -> [0, 1)
    // [0, 2) <= -1 -> {0, 1} <= -1 -> None
    pub fn where_less_than_or_eq(&self, rhs: i64) -> Option<Range> {
        let default = self.as_default();
        if rhs < default.start.value() {
            return None;
        }
        let new_end = i64::min(default.end.value(), rhs + 1);
        return Some(Range {
            start: default.start,
            end: RangeBound::Open(new_end),
        });
    }

    pub fn contains(&self, value: i64) -> bool {
        let default = self.as_default();
        return default.start.value() <= value && value < default.end.value();
    }

    fn minimal_containing(&self, other: &Range) -> Range {
        let self_default = self.as_default();
        let other_default = other.as_default();

        let start_val = i64::min(self_default.start.value(), other_default.start.value());
        let end_val = i64::max(self_default.end.value(), other_default.end.value());

        return Range::new(start_val, end_val);
    }

    pub fn continuous_union(&self, other: &Range) -> Option<Range> {
        // unimplemented!("fix this");
        let min_containing = self.minimal_containing(other);
        if min_containing.size() <= self.size() + other.size() {
            return Some(min_containing);
        }
        return None;

        // if self.end + 1 == other.start
        //     || self.contains(other.start)
        //     || other.end + 1 == self.start
        //     || self.contains(other.end)
        // {
        //     return Some(Range::new(
        //         i64::min(self.start, other.start),
        //         i64::max(self.end, other.end),
        //     ));
        // }

        // return None;
    }

    // pub fn union (&self, other: &Range) -> Vec<Range> {

    // }
}

impl Sub<&Range> for i64 {
    type Output = Range;
    fn sub(self, rhs: &Range) -> Self::Output {
        // unimplemented!("fix this");
        return Range {
            start: self - &rhs.end,
            end: self - &rhs.start,
        };
        // return Range::new(self - rhs.end, self - rhs.start);
    }
}

impl Sub<i64> for &Range {
    type Output = Range;

    fn sub(self, rhs: i64) -> Self::Output {
        return Range {
            start: &self.start - rhs,
            end: &self.end - rhs,
        };
    }
}

impl Add<i64> for Range {
    type Output = Range;

    fn add(self, rhs: i64) -> Self::Output {
        return Range {
            start: self.start + rhs,
            end: self.end + rhs,
        };
    }
}

impl Debug for Range {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}{},{}{}",
            self.start.start_char(),
            self.start,
            self.end,
            self.end.end_char()
        )
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn continuous_union_should_combine_closed_open_ranges() {
        let range_1 = Range::new(0, 1);
        let range_2 = Range::new(1, 2);

        let combined_1 = range_1.continuous_union(&range_2);
        let combined_2 = range_2.continuous_union(&range_1);

        assert_eq!(combined_1, Some(Range::new(0, 2)));
        assert_eq!(combined_2, Some(Range::new(0, 2)));
    }
}
