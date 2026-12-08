use crate::day07::equations::{Equations, along, int, var};
use crate::day07::instruction::Instruction;
use crate::toolbox::Position;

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
    fn constrain(&self, name: &str, equations: &Equations) {
        // name - other = offset
        equations.assert(|a| (var(name, a) - var(&self.other_name, a)).eq(int(along(self.other_position, a))));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day07::instruction_at::InstructionAt;

    #[test]
    fn create_from_input() {
        let instruction = InstructionFrom::from("-91,+60 from D");
        assert_eq!(instruction.other_name, "D");
        assert_eq!(instruction.other_position.x, -91);
        assert_eq!(instruction.other_position.y, 60);
    }

    #[test]
    fn constrains_position() {
        let equations = Equations::new();
        InstructionAt::from("at 10,20").constrain("A", &equations);
        InstructionFrom::from("-5,+5 from A").constrain("SHOVEL", &equations);
        assert_eq!(equations.position_of("SHOVEL"), Position::new(5, 25));
    }
}
