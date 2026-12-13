use crate::toolbox::{Direction, Grid, Position};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub fn shortest_path(grid: &Grid, start: Position, end: Position) -> Option<usize> {
    let mut to_visit = BinaryHeap::new();
    to_visit.push(Reverse((0, start)));

    let mut costs = HashMap::new();
    costs.insert(start, 0);

    while let Some(Reverse((cost, position))) = to_visit.pop() {
        if cost > costs[&position] {
            continue;
        }
        if position == end {
            return Some(cost);
        }

        for new_dir in Direction::all() {
            let new_pos = position.move_towards(&new_dir);
            if !grid.is_inbound(&new_pos) || grid.element_at_or_default(&new_pos) == &'#' {
                continue;
            }

            let new_cost = cost + 1;

            if new_cost < *costs.get(&new_pos).unwrap_or(&usize::MAX) {
                costs.insert(new_pos, new_cost);
                to_visit.push(Reverse((new_cost, new_pos)));
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_direct_path() {
        let grid = Grid::from("@..S");

        assert_eq!(shortest_path(&grid, Position::new(0, 0), Position::new(3, 0)), Some(3));
    }

    #[test]
    fn finds_shortest_path_around_walls() {
        let grid = Grid::from(".....\n.###.\n.#...\n.###.\n.....");

        assert_eq!(shortest_path(&grid, Position::new(0, 1), Position::new(4, 1)), Some(6));
    }

    #[test]
    fn returns_zero_when_start_is_destination() {
        let grid = Grid::from("@");

        assert_eq!(shortest_path(&grid, Position::new(0, 0), Position::new(0, 0)), Some(0));
    }

    #[test]
    fn returns_nove_when_destination_is_unreachable() {
        let grid = Grid::from("@#S");

        assert_eq!(shortest_path(&grid, Position::new(0, 0), Position::new(2, 0)), None);
    }
}
