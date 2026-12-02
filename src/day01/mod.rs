use itertools::Itertools;

fn part1(input: &str) -> usize {
    input
        .lines()
        .counts()
        .into_iter()
        .k_largest_by_key(3, |&(_, count)| count)
        .map(|(id, _)| id.parse::<usize>().unwrap())
        .product()
}

fn part2(input: &str) -> usize {
    input
        .lines()
        .counts()
        .into_iter()
        .k_smallest_by_key(3, |&(_, count)| count)
        .map(|(id, _)| id.parse::<usize>().unwrap())
        .product()
}

#[cfg(test)]
mod tests {
    use crate::day01::{part1, part2};
    use crate::toolbox::daily::DailyInput;

    #[test]
    fn solves_part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn solves_part1() {
        let input = DailyInput::get(1);
        assert_eq!(part1(&input), 165807936)
    }

    #[test]
    fn solves_part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }

    #[test]
    fn solves_part2() {
        let input = DailyInput::get(1);
        assert_eq!(part2(&input), 302342992)
    }

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
}
