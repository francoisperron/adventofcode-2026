use crate::day07::instruction::Instruction;
use crate::toolbox::Position;
use std::collections::HashMap;

pub struct InstructionBetween {
    other_a: String,
    other_b: String,
}

impl InstructionBetween {
    pub fn from(input: &str) -> Self {
        let (a, b) = input
            .strip_prefix("between ")
            .and_then(|s| s.split_once(" and ").map(|(a, b)| (a.to_string(), b.to_string())))
            .unwrap();
        Self { other_a: a, other_b: b }
    }
}

impl Instruction for InstructionBetween {
    fn position(&self, state: &HashMap<String, Box<dyn Instruction>>) -> Position {
        let other_a_position = state.get(&self.other_a).unwrap().position(state);
        let other_b_position = state.get(&self.other_b).unwrap().position(state);
        Position::new((other_a_position.x + other_b_position.x) / 2, (other_a_position.y + other_b_position.y) / 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_from_input() {
        let instruction = InstructionBetween::from("between E and B");
        assert_eq!(instruction.other_a, "E");
        assert_eq!(instruction.other_b, "B");
    }

    #[test]
    fn calculates_position_between() {
        let input = "SHOVEL is between A and B\nA is at 9960,13817\nB is at 10410,13777";
        let instructions: HashMap<String, Box<dyn Instruction>> = input.lines().map(<dyn Instruction>::from).collect();

        let instruction = instructions.get("SHOVEL").unwrap();
        assert_eq!(instruction.position(&instructions), Position::new(10185, 13797));
    }
}
