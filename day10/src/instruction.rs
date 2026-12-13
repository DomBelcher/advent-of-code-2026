#[derive(PartialEq, Eq, Hash, Clone)]
pub enum Instruction {
    Up,
    Down,
    Left,
    Right,
}

impl Instruction {
    pub const ALL: [Instruction; 4] = [
        Instruction::Up,
        Instruction::Down,
        Instruction::Left,
        Instruction::Right,
    ];
    // pub
}
