use crate::toolbox::{Grid, Position, shortest_path};
use itertools::Itertools;

pub struct Region {
    grid: Grid,
    robot_shelter_pairs: Vec<(Position, Position)>,
}

impl Region {
    pub fn from(input: &str) -> Self {
        let grid = Grid::from(input);
        let robot_shelter_pairs = grid.positions_of('@').sorted().zip(grid.positions_of('S').sorted()).collect();
        Self { grid, robot_shelter_pairs }
    }

    pub fn take_shelter(&self) -> usize {
        self.robot_shelter_pairs
            .iter()
            .map(|(robot, shelter)| shortest_path(&self.grid, *robot, *shelter).unwrap())
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_robots_and_shelters() {
        let region = Region::from("@...S\n..S.@\n@...S");

        assert_eq!(region.robot_shelter_pairs, vec![(Position::new(0, 0), Position::new(2, 1)), (Position::new(0, 2), Position::new(4, 0)), (Position::new(4, 1), Position::new(4, 2)),]);
    }

    #[test]
    fn sums_shortest_paths_for_paired_robots_and_shelters() {
        let region = Region::from("@..S\n...\n@S..");

        assert_eq!(region.take_shelter(), 8);
    }
}
