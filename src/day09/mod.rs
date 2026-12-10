mod board;
mod tile;

use crate::day09::board::Board;

fn part1(input: &str) -> usize {
    Board::from(input).deduce().print_time()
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

    const EXAMPLE: &str = "...#..
......
F...F.
L..7..
......
...#..";
}
