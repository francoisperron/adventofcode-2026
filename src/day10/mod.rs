mod movement_graph;
mod region;

use crate::day10::movement_graph::MovementGraph;
use crate::day10::region::Region;

fn part1(input: &str) -> usize {
    input.split("\n\n").map(|input| Region::from(input).take_shelter()).product()
}

fn part2(input: &str) -> usize {
    input.split("\n\n").map(|input| MovementGraph::from(input).take_shelter_together()).product()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolbox::daily::DailyInput;

    #[test]
    fn solves_part1_example() {
        assert_eq!(part1(EXAMPLE), 48384)
    }

    #[test]
    fn solves_part1() {
        let input = DailyInput::get(10);
        assert_eq!(part1(&input), 49312972800);
    }

    #[test]
    fn solves_part2_example() {
        assert_eq!(part2(EXAMPLE), 21 * 16 * 34)
    }

    #[test]
    fn solves_part2() {
        let input = DailyInput::get(10);
        assert_eq!(part2(&input), 1345225728);
    }

    const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
}
