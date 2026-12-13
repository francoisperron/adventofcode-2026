use crate::day12::doors::Doors;
use crate::toolbox::{Direction, Grid, shortest_path};
use itertools::Itertools;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Distances {
    distances: HashMap<(Direction, Direction), usize>,
}

impl Distances {
    pub fn new(distances: HashMap<(Direction, Direction), usize>) -> Distances {
        Distances { distances }
    }

    pub fn from(input: &str) -> Distances {
        let grid = Grid::from(input);

        let distances = Doors::positions(&grid)
            .into_iter()
            .array_combinations::<2>()
            .filter_map(|[(dir_a, pos_a), (dir_b, pos_b)]| shortest_path(&grid, pos_a, pos_b).map(|dist| [((dir_a, dir_b), dist), ((dir_b, dir_a), dist)]))
            .flatten()
            .collect();

        Distances { distances }
    }

    pub fn get(&self, from: Direction, to: Direction) -> Option<usize> {
        self.distances.get(&(from, to)).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_distance_for_each_doors_pair() {
        let distances = Distances::from(GRID);

        // From Left
        assert_eq!(distances.get(Direction::Left, Direction::Left), None);
        assert_eq!(distances.get(Direction::Left, Direction::Right), None);
        assert_eq!(distances.get(Direction::Left, Direction::Up), Some(4));
        assert_eq!(distances.get(Direction::Left, Direction::Down), None);

        // From Right
        assert_eq!(distances.get(Direction::Right, Direction::Left), None);
        assert_eq!(distances.get(Direction::Right, Direction::Right), None);
        assert_eq!(distances.get(Direction::Right, Direction::Up), None);
        assert_eq!(distances.get(Direction::Right, Direction::Down), Some(4));

        // From Up
        assert_eq!(distances.get(Direction::Up, Direction::Left), Some(4));
        assert_eq!(distances.get(Direction::Up, Direction::Right), None);
        assert_eq!(distances.get(Direction::Up, Direction::Up), None);
        assert_eq!(distances.get(Direction::Up, Direction::Down), None);

        // From Down
        assert_eq!(distances.get(Direction::Down, Direction::Left), None);
        assert_eq!(distances.get(Direction::Down, Direction::Right), Some(4));
        assert_eq!(distances.get(Direction::Down, Direction::Up), None);
        assert_eq!(distances.get(Direction::Down, Direction::Down), None);
    }

    const GRID: &str = "##.##
#..##
..#..
##..#
##.##";
}
