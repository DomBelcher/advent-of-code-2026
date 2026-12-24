#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub struct Location(pub String);

impl<'a> From<&'a str> for Location {
    fn from(value: &str) -> Self {
        return Location(value.to_string());
    }
}

impl Location {
    pub fn replace_from(&mut self, new_loc: &Location) {
        self.0 = new_loc.0.clone();
    }
}
