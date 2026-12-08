use crate::day07::instruction_at::InstructionAt;
use crate::day07::instruction_between::InstructionBetween;
use crate::day07::instruction_from::InstructionFrom;
use crate::toolbox::Position;
use std::collections::HashMap;

pub struct Instructions(HashMap<String, Box<dyn Instruction>>);

pub trait Instruction {
    fn position(&self, state: &HashMap<String, Box<dyn Instruction>>) -> Position;
}

impl dyn Instruction {
    pub fn from(input: &str) -> (String, Box<dyn Instruction>) {
        let (name, rest) = input.split_once(" is ").unwrap();
        let instruction: Box<dyn Instruction> = match rest {
            _ if rest.starts_with("at") => Box::new(InstructionAt::from(rest)),
            _ if rest.starts_with("between") => Box::new(InstructionBetween::from(rest)),
            _ => Box::new(InstructionFrom::from(rest)),
        };
        (name.to_string(), instruction)
    }
}
