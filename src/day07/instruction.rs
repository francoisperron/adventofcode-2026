use crate::day07::equations::Equations;
use crate::day07::instruction_at::InstructionAt;
use crate::day07::instruction_between::InstructionBetween;
use crate::day07::instruction_from::InstructionFrom;

pub trait Instruction {
    fn constrain(&self, name: &str, equations: &Equations);
}

impl dyn Instruction {
    pub fn apply(input: &str, equations: &Equations) {
        let (name, rest) = input.split_once(" is ").unwrap();
        let instruction: Box<dyn Instruction> = match rest {
            _ if rest.starts_with("at") => Box::new(InstructionAt::from(rest)),
            _ if rest.starts_with("between") => Box::new(InstructionBetween::from(rest)),
            _ => Box::new(InstructionFrom::from(rest)),
        };
        instruction.constrain(name, equations);
    }
}
