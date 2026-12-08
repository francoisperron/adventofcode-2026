use crate::day07::equations::{Equations, along, int, var};
use crate::day07::instruction::Instruction;
use crate::toolbox::Position;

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
    fn constrain(&self, name: &str, equations: &Equations) {
        // name = position
        equations.assert(|a| var(name, a).eq(int(along(self.position, a))));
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
    fn constrains_position() {
        let equations = Equations::new();
        InstructionAt::from("at 1,2").constrain("A", &equations);
        assert_eq!(equations.position_of("A"), Position::new(1, 2));
    }
}
