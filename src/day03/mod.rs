use crate::toolbox::{Grid, Position};

fn count_squares(input: &str) -> usize {
    let grid = Grid::from(input);
    let trees: Vec<_> = grid.positions_of('#').collect();

    trees
        .iter()
        .map(|first| {
            trees
                .iter()
                .filter(|second| {
                    if second.y != first.y || second.x <= first.x {
                        return false;
                    }
                    let bottom_y = first.y + second.x - first.x;
                    let third = Position::new(first.x, bottom_y);
                    let fourth = &Position::new(second.x, bottom_y);
                    *grid.element_at(&third) == '#' && *grid.element_at(fourth) == '#'
                })
                .count()
        })
        .sum()
}

fn count_rotated_squares(input: &str) -> usize {
    let grid = Grid::from(input);
    let trees: Vec<_> = grid.positions_of('#').collect();

    let sides: usize = trees
        .iter()
        .map(|first| {
            trees
                .iter()
                .filter(|second| {
                    let dx = second.x - first.x;
                    let dy = second.y - first.y;
                    if dx == 0 && dy == 0 {
                        return false;
                    }
                    let third = Position::new(second.x - dy, second.y + dx);
                    let fourth = Position::new(first.x - dy, first.y + dx);
                    *grid.element_at(&third) == '#' && *grid.element_at(&fourth) == '#'
                })
                .count()
        })
        .sum();

    sides / 4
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
