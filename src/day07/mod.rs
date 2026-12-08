mod equations;
mod instruction;
mod instruction_at;
mod instruction_between;
mod instruction_from;

use crate::day07::equations::Equations;
use crate::day07::instruction::Instruction;
use crate::toolbox::Position;

fn solve(input: &str, target: &str) -> Position {
    let equations = Equations::new();
    input.lines().for_each(|line| <dyn Instruction>::apply(line, &equations));
    equations.position_of(target)
}

fn part1(input: &str) -> Position {
    solve(input, "SHOVEL")
}

fn part2(input: &str) -> Position {
    solve(input, "X")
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

    #[test]
    fn solves_part2_with_linear_equations() {
        assert_eq!(part1("A is at 0,0\nA is between SHOVEL and X\nSHOVEL is 10,10 from X"), Position::new(5, 5));
    }

    #[test]
    fn solves_part2() {
        let input = DailyInput::get(7);
        assert_eq!(part2(&input), Position::new(11472, 12765));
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
