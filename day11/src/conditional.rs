use crate::range::Range;

pub enum Conditional {
    LessThan(i64),
    GreaterThan(i64),
}

impl Conditional {
    pub fn eval(&self, value: i64) -> bool {
        return match self {
            Conditional::GreaterThan(rhs) => &value > rhs,
            Conditional::LessThan(rhs) => &value < rhs,
        };
    }

    pub fn apply_range(&self, range: &Range) -> Option<Range> {
        return match self {
            Conditional::GreaterThan(rhs) => range.where_greater_than(*rhs),
            Conditional::LessThan(rhs) => range.where_less_than(*rhs),
        };
    }

    // find sub-range that does't pass the conditional
    pub fn failing_range(&self, range: &Range) -> Option<Range> {
        let range_default = range.as_default();

        return match self {
            Conditional::GreaterThan(rhs) => range_default.where_less_than_or_eq(*rhs),
            Conditional::LessThan(rhs) => range_default.where_greater_than_or_eq(*rhs),
        };
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn failing_range_1() {
        let conditional = Conditional::GreaterThan(2380);
        let input_range = Range::new(2380, 2382);
        let output = conditional.failing_range(&input_range);

        let expected = Range::new(2380, 2381);

        assert_eq!(output, Some(expected));
    }

    #[test]
    fn failing_range_2() {
        let conditional = Conditional::LessThan(1000);
        let input_range = Range::new(990, 1010);
        let output = conditional.failing_range(&input_range);

        let expected = Range::new(1000, 1010);

        assert_eq!(output, Some(expected));
    }
}
