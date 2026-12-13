use crate::day12::distances::Distances;
use crate::day12::doors::Doors;
use crate::toolbox::{Direction, Grid, Position};
use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

#[derive(Debug)]
pub struct Room {
    pub name: char,
    pub distances: Distances,
    grid: Grid,
}

impl Room {
    pub fn from(input: &str) -> Self {
        let (header, grid, distances) = input.split("\n\n").collect_tuple().unwrap();
        let name = header.chars().nth(6).unwrap();

        Room { name, grid: Grid::from(grid), distances: Distances::from(distances) }
    }

    pub fn next_level_room(&self, rooms: &[Room]) -> Room {
        let mut distances = HashMap::new();

        for start_dir in Direction::all() {
            for end_dir in Direction::all() {
                if let Some(dist) = Room::expand_shortest_path(&self.grid, rooms, start_dir, end_dir) {
                    distances.insert((start_dir, end_dir), dist);
                }
            }
        }

        Room { name: self.name, distances: Distances::new(distances), grid: self.grid.clone() }
    }

    pub fn expand_shortest_path(grid: &Grid, rooms: &[Room], start_dir: Direction, end_dir: Direction) -> Option<usize> {
        let start_pos = Doors::position(grid, start_dir);
        let end_pos = Doors::position(grid, end_dir);

        let mut to_visit = BinaryHeap::new();
        let mut costs: HashMap<(Position, Direction), usize> = HashMap::new();
        let mut best_exit = None;

        to_visit.push(Reverse((0, start_pos, start_dir)));
        costs.insert((start_pos, start_dir), 0);

        while let Some(Reverse((cost, pos, entry_dir))) = to_visit.pop() {
            if best_exit.is_some_and(|best| cost >= best) {
                break;
            }

            if cost > costs[&(pos, entry_dir)] {
                continue;
            }

            let sub_room_name = *grid.element_at_or_default(&pos);
            let sub_room = rooms.iter().find(|room| room.name == sub_room_name).unwrap();

            if pos == end_pos
                && let Some(internal_cost) = sub_room.distances.get(entry_dir, end_dir)
            {
                let total = cost + internal_cost;
                best_exit = Some(best_exit.map_or(total, |best| best.min(total)));
            }

            for exit_dir in Direction::all() {
                if let Some(internal) = sub_room.distances.get(entry_dir, exit_dir) {
                    let next_pos = pos.move_towards(&exit_dir);
                    if grid.is_inbound(&next_pos) {
                        let next_state = (next_pos, exit_dir.reverse());
                        let next_cost = cost + internal + 1;

                        if next_cost < *costs.get(&next_state).unwrap_or(&usize::MAX) {
                            costs.insert(next_state, next_cost);
                            to_visit.push(Reverse((next_cost, next_state.0, next_state.1)));
                        }
                    }
                }
            }
        }

        best_exit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_from_input() {
        let room = Room::from(ROOM);
        assert_eq!(room.name, '2');
        assert_eq!(room.grid, Grid::from("92299\n222t2\n222t2\n9t222\n29229"));
    }

    const ROOM: &str = r#"Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;
}
