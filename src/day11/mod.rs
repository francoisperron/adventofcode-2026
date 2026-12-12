use crate::day11::instruction::Instruction;
use crate::day11::range::Range;

mod condition;
mod instruction;
mod operation;
mod range;

fn part1(input: &str) -> isize {
    input.split('\n').map(Instruction::from).fold(2026, |acc, instruction| instruction.execute(acc))
}

fn part2(input: &str) -> isize {
    input
        .split('\n')
        .map(Instruction::from)
        .rev()
        .fold(vec![Range::new(2026, 2026)], |acc, instruction| instruction.execute_ranges(&acc))
        .iter()
        .map(Range::size)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolbox::daily::DailyInput;

    #[test]
    fn solves_part1_example() {
        assert_eq!(part1(EXAMPLE), 3545);
    }

    #[test]
    fn solves_part1() {
        let input = DailyInput::get(11);
        assert_eq!(part1(&input), 1475537180);
    }

    #[test]
    fn solves_part2_example() {
        assert_eq!(part2(EXAMPLE), 40);
    }

    #[test]
    fn solves_part2() {
        let input = DailyInput::get(11);
        assert_eq!(part2(&input), 126348086870458);
    }

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
}
