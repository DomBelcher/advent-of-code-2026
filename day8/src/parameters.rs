const SEED_STRING_PREFIX: &str = "Seed: ";
const START_STRING_PREFIX: &str = "Password start: ";
const LENGTH_STRING_PREFIX: &str = "Password length: ";

pub struct Parameters {
    pub seed: String,
    pub start: usize,
    pub length: usize,
}

impl TryFrom<Vec<&str>> for Parameters {
    type Error = ();

    fn try_from(input_params: Vec<&str>) -> Result<Self, Self::Error> {
        if input_params.len() != 3 {
            println!("wrong number of inputs");
            return Err(());
        }

        if !input_params[0].starts_with(SEED_STRING_PREFIX)
            || !input_params[1].starts_with(START_STRING_PREFIX)
            || !input_params[2].starts_with(LENGTH_STRING_PREFIX)
        {
            println!("Invalid strings");
            return Err(());
        }

        return Ok(Parameters {
            seed: parse_seed(input_params[0])?,
            start: parse_values(input_params[1])?,
            length: parse_values(input_params[2])?,
        });
    }
}

fn parse_values(value_string: &str) -> Result<usize, ()> {
    let parts = value_string.split_whitespace().collect::<Vec<_>>();
    if parts.len() != 3 {
        println!("wrong number of parts");
        return Err(());
    }
    return usize::from_str_radix(parts[2], 10).map_err(|_| ());
}

fn parse_seed(seed_string: &str) -> Result<String, ()> {
    let parts = seed_string.split_whitespace().collect::<Vec<_>>();
    if parts.len() != 2 {
        println!("wrong number of parts");
        return Err(());
    }
    return Ok(parts[1].to_string());
}
