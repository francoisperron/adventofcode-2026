use crate::day07::instruction::Instruction;
use crate::toolbox::Position;
use std::collections::HashMap;

pub struct InstructionFrom {
    other_name: String,
    other_position: Position,
}

impl InstructionFrom {
    pub fn from(input: &str) -> Self {
        let (position, name) = input.split_once(" from ").unwrap();
        let (x, y) = position
            .split_once(",")
            .map(|(x, y)| (x.parse::<isize>().unwrap(), y.parse::<isize>().unwrap()))
            .unwrap();

        Self { other_name: name.to_string(), other_position: Position::new(x, y) }
    }
}

impl Instruction for InstructionFrom {
    fn position(&self, state: &HashMap<String, Box<dyn Instruction>>) -> Position {
        let other_position = state.get(&self.other_name).unwrap().position(state);
        other_position + self.other_position
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_from_input() {
        let instruction = InstructionFrom::from("-91,+60 from D");
        assert_eq!(instruction.other_name, "D");
        assert_eq!(instruction.other_position.x, -91);
        assert_eq!(instruction.other_position.y, 60);
    }

    #[test]
    fn calculates_position_from_other() {
        let input = "SHOVEL is -5,+5 from A\nA is at 10,20";
        let instructions: HashMap<String, Box<dyn Instruction>> = input.lines().map(<dyn Instruction>::from).collect();

        let instruction = instructions.get("SHOVEL").unwrap();
        assert_eq!(instruction.position(&instructions), Position::new(5, 25));
    }
}
