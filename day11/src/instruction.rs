use std::collections::HashSet;

use crate::{conditional::Conditional, int_range_set::IntRangeSet, range::Range};

pub struct Instruction {
    instruction_type: InstructionType,
    conditional: Option<Conditional>,
    value: i64,
}

impl Instruction {
    pub fn apply_to(&self, acc_value: i64) -> i64 {
        if self
            .conditional
            .as_ref()
            .is_some_and(|conditional| !conditional.eval(acc_value))
        {
            return acc_value;
        }

        return match self.instruction_type {
            InstructionType::Addition => acc_value + self.value,
            InstructionType::Subtraction => self.value - acc_value,
        };
    }

    // first attempt for part 2
    // it's far too slow because the number of values grows exponentially
    pub fn unwind(&self, output_value: i64) -> HashSet<i64> {
        let mut valid_inputs = HashSet::new();
        if self
            .conditional
            .as_ref()
            .is_some_and(|conditional| !conditional.eval(output_value))
        {
            // output value wouldn't pass conditional
            // therefore if input, would be output
            valid_inputs.insert(output_value);
        }

        let unwound = match self.instruction_type {
            InstructionType::Addition => output_value - self.value,
            InstructionType::Subtraction => self.value - output_value,
        };

        if self
            .conditional
            .as_ref()
            .is_some_and(|conditional| !conditional.eval(unwound))
        {
            // unwound value would not pass conditionl
            return valid_inputs;
        }
        valid_inputs.insert(unwound);
        return valid_inputs;
    }

    pub fn unwind_range(&self, output_range: &Range) -> IntRangeSet {
        let mut unwound = IntRangeSet::new();
        if let Some(fails_conditional) = self
            .conditional
            .as_ref()
            .and_then(|conditional| conditional.failing_range(output_range))
        {
            // sub-range that fails the conditional
            // if input, would be output
            // println!("Adding range {:?}", fails_conditional);
            unwound.insert(fails_conditional);
        }

        let unwound_range = match self.instruction_type {
            InstructionType::Addition => output_range - self.value,
            InstructionType::Subtraction => self.value - output_range,
        };

        // println!("Range {:?} unwound to {:?}", output_range, unwound_range);

        if let Some(passes_conditional) = self
            .conditional
            .as_ref()
            .and_then(|conditional| conditional.apply_range(&unwound_range))
        {
            // sub-range that passes the conditional
            // if input, would be output
            // println!("Adding range {:?}", passes_conditional);
            unwound.insert(passes_conditional);
        } else if self.conditional.is_none() {
            // println!("Adding range {:?}", unwound_range);
            unwound.insert(unwound_range);
        }

        return unwound;
    }
}

impl TryFrom<&str> for Instruction {
    type Error = ();

    fn try_from(instruction_data: &str) -> Result<Self, Self::Error> {
        let parts = instruction_data.split_whitespace().collect::<Vec<_>>();
        if parts.len() < 5 || parts[0] != "acc" || parts[1] != "=" {
            return Err(());
        }

        let value;
        let instruction_type;

        if parts[2] == "acc" && parts[3] == "+" {
            instruction_type = InstructionType::Addition;
            value = i64::from_str_radix(parts[4], 10).map_err(|_| ())?;
        } else if parts[3] == "-" && parts[4] == "acc" {
            instruction_type = InstructionType::Subtraction;
            value = i64::from_str_radix(parts[2], 10).map_err(|_| ())?;
        } else {
            return Err(());
        }

        let conditional;
        if parts.len() == 9 {
            if parts[6] != "acc" {
                return Err(());
            }
            let conditional_value = i64::from_str_radix(parts[8], 10).map_err(|_| ())?;
            conditional = match parts[7] {
                "<" => Some(Conditional::LessThan(conditional_value)),
                ">" => Some(Conditional::GreaterThan(conditional_value)),
                _ => return Err(()),
            }
        } else if parts.len() > 5 {
            return Err(());
        } else {
            conditional = None;
        }

        return Ok(Instruction {
            instruction_type,
            value,
            conditional: conditional,
        });
    }
}

pub enum InstructionType {
    Addition,
    Subtraction,
}

#[cfg(test)]
mod test {
    use super::*;
    // use crate::int_range_set::IntRangeSet;

    #[test]
    fn should_unwind_step_0() {
        let instruction =
            Instruction::try_from("acc = acc + -359").expect("Should parse correctly");

        let unwound = instruction.unwind_range(&Range::new(2026, 2027));

        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(2385, 2386));

        assert_eq!(unwound, expected)
    }

    #[test]
    fn should_unwind_step_1() {
        let instruction = Instruction::try_from("acc = 4769 - acc if acc < 2385")
            .expect("Should parse correctly");

        let unwound = instruction.unwind_range(&Range::new(2385, 2386));

        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(2384, 2386));

        assert_eq!(unwound, expected)
    }

    #[test]
    fn should_unwind_step_2() {
        let instruction =
            Instruction::try_from("acc = acc + -1 if acc < 2384").expect("Should parse correctly");

        let unwound = instruction.unwind_range(&Range::new(2384, 2386));

        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(2384, 2386));

        assert_eq!(unwound, expected)
    }

    #[test]
    fn should_unwind_step_3() {
        let instruction = Instruction::try_from("acc = 4765 - acc if acc < 2382")
            .expect("Should parse correctly");

        let unwound = instruction.unwind_range(&Range::new(2384, 2386));

        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(2380, 2382));
        expected.insert(Range::new(2384, 2386));

        assert_eq!(unwound, expected)
    }

    #[test]
    fn should_unwind_step_4() {
        let instruction =
            Instruction::try_from("acc = acc + 1 if acc > 2380").expect("Should parse correctly");

        let unwound = instruction.unwind_range(&Range::new(2384, 2386));

        let mut expected = IntRangeSet::new();
        // expected.insert(Range::new(2380, 2381));
        expected.insert(Range::new(2383, 2385));

        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(2380, 2382));

        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(2380, 2381));
        // expected.insert(Range::new(2383, 2385));

        assert_eq!(unwound, expected);
    }

    #[test]
    fn should_unwind_step_5() {
        let instruction = Instruction::try_from("acc = 4773 - acc if acc > 2385")
            .expect("Should parse correctly");

        let unwound = instruction.unwind_range(&Range::new(2380, 2381));

        let mut expected = IntRangeSet::new();
        // expected.insert(Range::new(2380, 2381));
        expected.insert(Range::new(2380, 2381));
        expected.insert(Range::new(2393, 2394));

        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(2383, 2385));

        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(2383, 2385));
        expected.insert(Range::new(2389, 2391));
        // expected.insert(Range::new(2383, 2385));

        assert_eq!(unwound, expected);
    }

    #[test]
    fn should_unwind_step_6() {
        let instruction =
            Instruction::try_from("acc = 3937 - acc").expect("Should parse correctly");

        let unwound = instruction.unwind_range(&Range::new(2380, 2381));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1557, 1558));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(2393, 2394));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1544, 1545));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(2383, 2385));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1553, 1555));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(2389, 2391));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1547, 1549));
        assert_eq!(unwound, expected);
    }

    #[test]
    fn should_unwind_step_7() {
        let instruction =
            Instruction::try_from("acc = acc + -8 if acc > 1554").expect("Should parse correctly");

        let unwound = instruction.unwind_range(&Range::new(1544, 1545));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1544, 1545));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1557, 1558));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1565, 1566));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1553, 1555));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1553, 1555));
        expected.insert(Range::new(1561, 1563));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1547, 1549));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1547, 1549));
        expected.insert(Range::new(1555, 1557));
        assert_eq!(unwound, expected);
    }

    #[test]
    fn should_unwind_step_8() {
        let instruction = Instruction::try_from("acc = acc + 513").expect("Should parse correctly");

        let unwound = instruction.unwind_range(&Range::new(1544, 1545));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1031, 1032));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1565, 1566));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1052, 1053));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1561, 1563));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1048, 1050));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1553, 1555));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1040, 1042));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1547, 1549));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1034, 1036));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1555, 1557));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1042, 1044));
        assert_eq!(unwound, expected);
    }

    #[test]
    fn should_unwind_step_9() {
        let instruction = Instruction::try_from("acc = 2109 - acc if acc > 1055")
            .expect("Should parse correctly");

        let unwound = instruction.unwind_range(&Range::new(1031, 1032));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1031, 1032));
        expected.insert(Range::new(1078, 1079));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1052, 1053));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1052, 1053));
        expected.insert(Range::new(1057, 1058));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1048, 1050));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1048, 1050));
        expected.insert(Range::new(1060, 1062));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1040, 1042));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1040, 1042));
        expected.insert(Range::new(1068, 1070));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1034, 1036));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1034, 1036));
        expected.insert(Range::new(1074, 1076));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1042, 1044));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1042, 1044));
        expected.insert(Range::new(1066, 1068));
        assert_eq!(unwound, expected);
    }

    #[test]
    fn should_unwind_step_10() {
        let instruction = Instruction::try_from("acc = 2109 - acc if acc > 1055")
            .expect("Should parse correctly");

        let unwound = instruction.unwind_range(&Range::new(1031, 1032));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1031, 1032));
        expected.insert(Range::new(1078, 1079));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1052, 1053));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1052, 1053));
        expected.insert(Range::new(1057, 1058));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1048, 1050));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1048, 1050));
        expected.insert(Range::new(1060, 1062));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1040, 1042));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1040, 1042));
        expected.insert(Range::new(1068, 1070));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1034, 1036));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1034, 1036));
        expected.insert(Range::new(1074, 1076));
        assert_eq!(unwound, expected);

        let unwound = instruction.unwind_range(&Range::new(1042, 1044));
        let mut expected = IntRangeSet::new();
        expected.insert(Range::new(1042, 1044));
        expected.insert(Range::new(1066, 1068));
        assert_eq!(unwound, expected);
    }

    #[test]
    fn should_unwind_step_10_with_merge() {
        let instruction = Instruction::try_from("acc = 2109 - acc if acc > 1055")
            .expect("Should parse correctly");

        println!("----START----");
        let mut start_ranges = IntRangeSet::new();
        start_ranges.insert(Range::new(1031, 1032));
        start_ranges.insert(Range::new(1052, 1053));
        start_ranges.insert(Range::new(1048, 1050));
        start_ranges.insert(Range::new(1040, 1042));
        start_ranges.insert(Range::new(1034, 1036));
        start_ranges.insert(Range::new(1042, 1044));

        println!("----EXPECTED----");
        let mut expected_ranges = IntRangeSet::new();
        expected_ranges.insert(Range::new(1031, 1032));
        expected_ranges.insert(Range::new(1078, 1079));
        expected_ranges.insert(Range::new(1052, 1053));
        expected_ranges.insert(Range::new(1057, 1058));
        expected_ranges.insert(Range::new(1048, 1050));
        expected_ranges.insert(Range::new(1060, 1062));
        expected_ranges.insert(Range::new(1040, 1042));
        expected_ranges.insert(Range::new(1068, 1070));
        expected_ranges.insert(Range::new(1034, 1036));
        expected_ranges.insert(Range::new(1074, 1076));
        expected_ranges.insert(Range::new(1042, 1044));
        expected_ranges.insert(Range::new(1066, 1068));

        println!("----UNWOUND----");
        let mut unwound = IntRangeSet::new();
        println!("start_ranges: {:?}", start_ranges);
        for range in start_ranges.ranges() {
            println!("unwinding: {:?}", range);
            let output = instruction.unwind_range(range);
            println!("merging in ranges: {:?}", output);
            unwound.merge(output);
        }

        println!("{:?}", unwound.ordered_starts);
        println!("{:?}", expected_ranges.ordered_starts);

        assert_eq!(unwound, expected_ranges);
    }
}
