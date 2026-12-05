use std::{collections::HashSet, format, fs, ops::Index, panic, println, unimplemented, vec};

const FILENAME: &str = "./input/input.txt";

const MAX_BUTTON_PRESSES: usize = 3;
const MAX_VALUE: u32 = 9999;

fn main() {
    let buttons_list = parse_input(FILENAME);
    if buttons_list.is_err() {
        panic!("Invalid input")
    }
    println!("{:?}", buttons_list);

    let buttons = buttons_list
        .expect("must be ok")
        .iter()
        .map(|b| b.clone())
        .collect::<HashSet<_>>();

    let mut end_numbers = HashSet::<u32>::new();
    end_numbers.insert(0);
    let mut sequences: Vec<Sequence> = vec![Sequence::new()];
    // let mut prev_sequences =

    for iteration in 0..MAX_BUTTON_PRESSES {
        let mut new_sequences = vec![];
        for next_button in buttons.iter() {
            for sequence in sequences.iter() {
                let new_sequence = sequence.apply(next_button);
                if !end_numbers.contains(&new_sequence.value) {
                    end_numbers.insert(new_sequence.value);
                    new_sequences.push(new_sequence);
                }
                // end_numbers.insert(new_sequence.value);
                // new_sequences.push(new_sequence);
            }
        }
        sequences = new_sequences;
    }

    println!("Able to calculate numbers:");
    println!("{:?}", end_numbers);

    println!(
        "Sum: {}",
        end_numbers.iter().fold(0, |acc, curr| acc + curr)
    );

    let mut sequences: Vec<Sequence> = vec![Sequence::new()];
    let mut has_effect = true;
    let mut end_numbers = HashSet::<u32>::new();
    while has_effect {
        has_effect = false;

        let mut new_sequences = vec![];
        for next_button in buttons.iter() {
            for sequence in sequences.iter() {
                let new_sequence = sequence.apply(next_button);
                if !end_numbers.contains(&new_sequence.value)
                    && sequence.value != new_sequence.value
                {
                    end_numbers.insert(new_sequence.value);
                    new_sequences.push(new_sequence);
                    has_effect = true;
                }
                // end_numbers.insert(new_sequence.value);
                // new_sequences.push(new_sequence);
            }
        }
        sequences = new_sequences;
    }

    println!("Able to calculate numbers:");
    println!("{:?}", end_numbers);

    println!(
        "Sum: {}",
        end_numbers.iter().fold(0, |acc, curr| acc + curr)
    );
    // println!("Sequences");
    // println!("{:?}", sequences);
}

#[derive(Debug)]
struct Sequence {
    buttons: Vec<Button>,
    value: u32,
}

impl Sequence {
    fn new() -> Self {
        return Sequence {
            buttons: vec![],
            value: 0,
        };
    }

    fn apply(&self, next: &Button) -> Self {
        let mut next_button_sequence = self.buttons.clone();
        next_button_sequence.push(next.clone());

        let mut next_value = next.apply_to(self.value);
        if next_value > MAX_VALUE {
            next_value = self.value;
        }

        return Self {
            buttons: next_button_sequence,
            value: next_value,
        };
    }
}

#[derive(PartialEq, Eq, Hash, Clone, Debug)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Button {
    fn apply_to(&self, current_value: u32) -> u32 {
        return match self {
            Button::Append(new_value) => append(current_value, *new_value),
            Button::Multiply(multiplicand) => multiply(current_value, *multiplicand),
            Button::Divide(dividend) => divide(current_value, *dividend),
            Button::Replace(search_value, new_value) => {
                return replace(current_value, *search_value, *new_value);
            }
            Button::Octal => octal(current_value),
            Button::Backspace => backspace(current_value),
            _ => 0,
        };
    }
}

fn append(current_value: u32, new_value: u32) -> u32 {
    if current_value == 0 {
        return new_value;
    }

    let radix = new_value.checked_ilog10().unwrap() + 1;
    return current_value * 10_u32.pow(radix) + new_value;
}

fn multiply(current_value: u32, new_value: u32) -> u32 {
    return current_value * new_value;
}

fn divide(current_value: u32, new_value: u32) -> u32 {
    return current_value / new_value;
}

// would be fun to do this without stringifying
fn replace(current_value: u32, search_value: u32, new_value: u32) -> u32 {
    let search_value_char = search_value
        .to_string()
        .chars()
        .next()
        .expect("Must have at least 1 digit");
    let new_value_char = new_value
        .to_string()
        .chars()
        .next()
        .expect("Must have at least 1 digit");
    let new_string = current_value
        .to_string()
        .chars()
        .map(move |c| {
            if c == search_value_char {
                new_value_char
            } else {
                c
            }
        })
        .collect::<String>();
    return u32::from_str_radix(new_string.as_str(), 10).expect("Parse should succeed");
}

// would be fun to do this without stringifying
fn octal(current_value: u32) -> u32 {
    return u32::from_str_radix(format!("{current_value:o}").as_str(), 10).unwrap();
}

fn backspace(current_value: u32) -> u32 {
    return current_value / 10;
}

impl TryFrom<&str> for Button {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        // println!("Parsing input {}", value);
        let maybe_button = match value {
            "[oct]" => Ok(Button::Octal),
            "[bksp]" => Ok(Button::Backspace),
            _ => Err(()),
        };
        if maybe_button.is_ok() {
            return maybe_button;
        }

        let chars = value.chars().collect::<Vec<_>>();
        let n_chars = chars.len();
        if chars.first() != Some(&'[') || chars.last() != Some(&']') {
            return Err(());
        }

        let maybe_display = parse_integer(&chars[1..n_chars - 1]);
        if maybe_display.is_ok() {
            return maybe_display.map(|int| Button::Append(int));
        }

        let maybe_multiply = parse_multiply(&chars[1..n_chars - 1]);
        if maybe_multiply.is_ok() {
            return maybe_multiply;
        }

        let maybe_divide = parse_divide(&chars[1..n_chars - 1]);
        if maybe_divide.is_ok() {
            return maybe_divide;
        }

        let maybe_replace = parse_replace(&chars[1..n_chars - 1]);
        if maybe_replace.is_ok() {
            return maybe_replace;
        }

        // println!("unable to parse");

        return Err(());
    }
}

fn parse_multiply(chars: &[char]) -> Result<Button, ()> {
    if chars.first() != Some(&'*') {
        return Err(());
    }

    return parse_integer(&chars[1..]).map(|int| Button::Multiply(int));
}

fn parse_divide(chars: &[char]) -> Result<Button, ()> {
    if chars.first() != Some(&'/') {
        return Err(());
    }

    return parse_integer(&chars[1..]).map(|int| Button::Divide(int));
}

fn parse_replace(chars: &[char]) -> Result<Button, ()> {
    let maybe_arrow_idx = chars.iter().position(|c| c == &'-');
    if maybe_arrow_idx.is_none() {
        return Err(());
    }
    let arrow_idx = maybe_arrow_idx.expect("Must be some");
    if chars.get(arrow_idx + 1) != Some(&'>') {
        return Err(());
    }

    let maybe_first_int = parse_integer(&chars[..arrow_idx]);
    let maybe_second_int = parse_integer(&chars[arrow_idx + 2..]);

    if maybe_first_int.is_err() || maybe_second_int.is_err() {
        return Err(());
    }

    let first_int = maybe_first_int.expect("must be ok");
    let second_int = maybe_second_int.expect("must be ok");

    return Ok(Button::Replace(first_int, second_int));
}

fn parse_integer(chars: &[char]) -> Result<u32, ()> {
    // println!("attempting to parse value [{:?}] as i32", chars);
    let string = chars.iter().collect::<String>();
    return u32::from_str_radix(string.as_str(), 10).map_err(|_| ());
}

fn parse_input(filename: &str) -> Result<Vec<Button>, ()> {
    return fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(|line| line.split_whitespace())
        .flatten()
        .map(|chunk| Button::try_from(chunk))
        .collect();
}

#[cfg(test)]
mod test {
    use std::assert_eq;

    use crate::octal;

    #[test]
    fn test_octal() {
        assert_eq!(173, octal(123))
    }
}
