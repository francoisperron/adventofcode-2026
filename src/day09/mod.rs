mod board;
mod tile;
mod trace;

use crate::day09::board::Board;

fn part1(input: &str) -> usize {
    Board::from(input).deduce().print_time()
}

fn part2(input: &str) -> usize {
    Board::from(input).fully_deduce().print_time()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolbox::daily::DailyInput;

    #[test]
    fn solves_part1_example() {
        assert_eq!(part1(EXAMPLE), 290521)
    }

    #[test]
    fn solves_part1() {
        let input = DailyInput::get(9);
        assert_eq!(part1(&input), 7966856582);
    }

    #[test]
    fn solves_part2_example() {
        assert_eq!(part2(EXAMPLE), 662985)
    }

    #[test]
    fn solves_part2() {
        let input = DailyInput::get(9);
        assert_eq!(part2(&input), 8632973240)
    }

    const EXAMPLE: &str = "...#..
......
F...F.
L..7..
......
...#..";
}
