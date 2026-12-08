use crate::day07::instruction::Instruction;
use crate::toolbox::Position;
use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub struct InstructionAt {
    position: Position,
}

impl InstructionAt {
    pub fn from(input: &str) -> Self {
        let (x, y) = input
            .strip_prefix("at ")
            .and_then(|s| s.split_once(','))
            .map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap()))
            .unwrap();
        Self { position: Position::new(x, y) }
    }
}

impl Instruction for InstructionAt {
    fn position(&self, _state: &HashMap<String, Box<dyn Instruction>>) -> Position {
        self.position
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_from_input() {
        let instruction = InstructionAt::from("at 10606,13707");
        assert_eq!(instruction.position, Position::new(10606, 13707));
    }

    #[test]
    fn gives_its_position() {
        let instruction = InstructionAt::from("at 1,2");
        assert_eq!(instruction.position(&mut Default::default()), Position::new(1, 2));
    }
}
