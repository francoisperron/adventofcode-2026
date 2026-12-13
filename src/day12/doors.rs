use crate::toolbox::{Direction, Grid, Position};

pub struct Doors;
impl Doors {
    pub fn positions(grid: &Grid) -> [(Direction, Position); 4] {
        Direction::all().map(|dir| (dir, Doors::position(grid, dir)))
    }

    pub fn position(grid: &Grid, direction: Direction) -> Position {
        match direction {
            Direction::Left => Position::new(0, grid.max_y / 2),
            Direction::Right => Position::new(grid.max_x - 1, grid.max_y / 2),
            Direction::Up => Position::new(grid.max_x / 2, 0),
            Direction::Down => Position::new(grid.max_x / 2, grid.max_y - 1),
        }
    }
}
