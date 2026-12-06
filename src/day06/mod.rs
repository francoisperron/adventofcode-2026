use crate::day06::connections::Lights;
use crate::toolbox::Position;

mod connections;

fn part1(input: &str) -> usize {
    Lights::from(input).middle_light_id()
}

fn part2(input: &str, pattern: Vec<(usize, Position)>, light_to_find: usize) -> Position {
    Lights::from(input).locate(&pattern, light_to_find)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolbox::Position;
    use crate::toolbox::daily::DailyInput;

    #[test]
    fn solves_part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn solves_part1() {
        let input = DailyInput::get(6);
        assert_eq!(part1(&input), 1009);
    }

    #[test]
    fn solves_part2_example() {
        let pattern: Vec<(usize, Position)> = vec![(1, Position::new(11, 20)), (2, Position::new(10, 22)), (3, Position::new(12, 20))];
        let light_to_find: usize = 7;

        assert_eq!(part2(EXAMPLE, pattern, light_to_find), Position::new(12, 22));
    }

    #[test]
    fn solves_part2() {
        let input = DailyInput::get(6);
        let pattern: Vec<(usize, Position)> = vec![(1, Position::new(47, 30)), (2, Position::new(29, 59)), (3, Position::new(56, 35))];
        let light_to_find: usize = 2026;

        assert_eq!(part2(&input, pattern, light_to_find), Position::new(32, 40));
    }

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
}
