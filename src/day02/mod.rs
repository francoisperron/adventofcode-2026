use itertools::Itertools;
use std::cmp::Reverse;

const WAYPOINTS: &str = "roygbv";
const START: usize = 0;

fn part1(input: &str) -> usize {
    input
        .chars()
        .map(|c| WAYPOINTS.find(c).unwrap())
        .fold((0, START), |(steps, pos), cur| if pos < cur { (steps + cur - pos, cur) } else { (steps + WAYPOINTS.len() + cur - pos, cur) })
        .0
}

fn part2(input: &str) -> usize {
    input
        .chars()
        .map(|c| WAYPOINTS.find(c).unwrap())
        .sorted_by_key(|&i| (i != START, Reverse(i)))
        .fold((0, START), |(steps, pos), cur| if pos < cur { (steps + cur - pos, cur) } else { (steps + WAYPOINTS.len() + cur - pos, cur) })
        .0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolbox::daily::DailyInput;

    #[test]
    fn solves_part1_examples() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn solves_part1() {
        let input = DailyInput::get(2);
        assert_eq!(part1(&input), 3937);
    }

    #[test]
    fn solves_part2_examples() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("rvvvbg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn solves_part2() {
        let input = DailyInput::get(2);
        assert_eq!(part2(&input), 6397);
    }
}
