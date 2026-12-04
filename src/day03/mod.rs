use crate::toolbox::{Grid, Position};

fn count_squares(input: &str) -> usize {
    let on_the_same_line = |side: &Position| side.y == 0;
    count_squares_with(input, on_the_same_line)
}

fn count_rotated_squares(input: &str) -> usize {
    let all_sides = |_: &Position| true;
    count_squares_with(input, all_sides)
}

fn count_squares_with(input: &str, is_allowed: impl Fn(&Position) -> bool) -> usize {
    let grid = Grid::from(input);
    let trees: Vec<_> = grid.positions_of('#').collect();

    trees
        .iter()
        .flat_map(|&first| trees.iter().map(move |&second| (first, second)))
        .filter(|&(first, second)| {
            let side = second - first;
            let adjacent_side = Position::new(-side.y, side.x);

            let third = first + adjacent_side;
            let fourth = second + adjacent_side;

            side.x > 0 && side.y >= 0 && is_allowed(&side) && grid.is_element_at_a(&third, '#') && grid.is_element_at_a(&fourth, '#')
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolbox::daily::DailyInput;

    #[test]
    fn solves_part1_examples() {
        assert_eq!(count_squares("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(count_squares(".#..#\n.....\n.....\n.#..#\n....."), 1);
        assert_eq!(count_squares(".....\n.....\n.##..\n.##..\n....."), 1);
        assert_eq!(count_squares("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);
        assert_eq!(count_squares("#####\n#####\n#####\n#####\n#####"), 30);
    }

    #[test]
    fn solves_part1() {
        let input = DailyInput::get(3);
        assert_eq!(count_squares(&input), 322);
    }

    #[test]
    fn solves_part2_examples() {
        assert_eq!(count_rotated_squares("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(count_rotated_squares(".#...\n....#\n.....\n#....\n...#."), 1);
        assert_eq!(count_rotated_squares("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."), 6);
    }

    #[test]
    fn solves_part2() {
        let input = DailyInput::get(3);
        assert_eq!(count_rotated_squares(&input), 1281);
    }
}
