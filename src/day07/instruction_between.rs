use crate::day07::equations::{Equations, int, var};
use crate::day07::instruction::Instruction;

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
    fn constrain(&self, name: &str, equations: &Equations) {
        // 2 * name - a - b = 0
        equations.assert(|a| (var(name, a) * int(2) - var(&self.other_a, a) - var(&self.other_b, a)).eq(int(0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day07::instruction_at::InstructionAt;
    use crate::toolbox::Position;

    #[test]
    fn creates_from_input() {
        let instruction = InstructionBetween::from("between E and B");
        assert_eq!(instruction.other_a, "E");
        assert_eq!(instruction.other_b, "B");
    }

    #[test]
    fn constrains_position() {
        let equations = Equations::new();
        InstructionAt::from("at 0,0").constrain("A", &equations);
        InstructionAt::from("at 10,20").constrain("B", &equations);
        InstructionBetween::from("between A and B").constrain("SHOVEL", &equations);
        assert_eq!(equations.position_of("SHOVEL"), Position::new(5, 10));
    }
}
