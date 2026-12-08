mod instruction;
mod instruction_at;
mod instruction_between;
mod instruction_from;

use crate::day07::instruction::Instruction;
use crate::toolbox::Position;
use std::collections::HashMap;

fn part1(input: &str) -> Position {
    let instructions: HashMap<String, Box<dyn Instruction>> = input.lines().map(<dyn Instruction>::from).collect();
    let shovel = instructions.get("SHOVEL").unwrap();
    shovel.position(&instructions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolbox::Position;
    use crate::toolbox::daily::DailyInput;

    #[test]
    fn solves_with_at() {
        assert_eq!(part1("SHOVEL is at 1,2"), Position::new(1, 2));
    }

    #[test]
    fn solves_with_from() {
        assert_eq!(part1("SHOVEL is -5,+5 from A\nA is at 10,20"), Position::new(5, 25));
    }

    #[test]
    fn solves_with_between() {
        assert_eq!(part1("SHOVEL is between A and B\nA is at 9960,13817\nB is at 10410,13777"), Position::new(10185, 13797));
    }

    #[test]
    fn solves_part1_example() {
        assert_eq!(part1(EXAMPLE), Position::new(10185, 13797));
    }

    #[test]
    fn solves_part1() {
        let input = DailyInput::get(7);
        assert_eq!(part1(&input), Position::new(19154, 14022));
    }

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
}
