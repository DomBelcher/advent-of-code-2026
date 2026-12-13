const PATH_CHAR: char = '.';
const CYRSTAL_CHAR: char = '#';
const ROBOT_CHAR: char = '@';
const SHELTER_CHAR: char = 'S';

#[derive(PartialEq, Eq, Clone)]
pub enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl TryFrom<char> for Tile {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        return match value {
            PATH_CHAR => Ok(Tile::Path),
            CYRSTAL_CHAR => Ok(Tile::Crystal),
            ROBOT_CHAR => Ok(Tile::Robot),
            SHELTER_CHAR => Ok(Tile::Shelter),
            _ => Err(()),
        };
    }
}
