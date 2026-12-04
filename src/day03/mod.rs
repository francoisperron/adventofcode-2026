use crate::toolbox::{Grid, Position};

fn count_squares(input: &str) -> usize {
    let grid = Grid::from(input);
    let trees: Vec<_> = grid.positions_of('#').collect();

    trees
        .iter()
        .map(|left| {
            trees
                .iter()
                .filter(|right| {
                    if right.y != left.y || right.x <= left.x {
                        return false;
                    }
                    let bottom_y = left.y + right.x - left.x;
                    *grid.element_at(&Position::new(left.x, bottom_y)) == '#' && *grid.element_at(&Position::new(right.x, bottom_y)) == '#'
                })
                .count()
        })
        .sum()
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
}
