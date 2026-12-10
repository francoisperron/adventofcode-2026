use crate::day09::tile::Tile;
use crate::day09::trace::Trace;
use crate::toolbox::{Direction, Grid, Position};

pub struct Board {
    grid: Grid,
}

impl Board {
    pub fn from(input: &str) -> Self {
        Self { grid: Grid::from(input) }
    }

    pub fn fully_deduce(mut self) -> Board {
        let trace = Trace::from(&self.grid).solve();
        for pos in self.grid.positions_of('.').collect::<Vec<_>>() {
            let connections = trace.connections(pos);
            self.grid.set_element_at(&pos, Tile::joining(connections[0], connections[1]).symbol());
        }
        self
    }

    pub fn deduce(mut self) -> Board {
        loop {
            let mut changed = false;
            for pos in self.grid.positions_of('.').collect::<Vec<_>>() {
                if let Some(c) = self.deduce_tile(pos) {
                    self.grid.set_element_at(&pos, c);
                    changed = true;
                }
            }

            if !changed {
                return self;
            }
        }
    }

    fn deduce_tile(&self, pos: Position) -> Option<char> {
        let open = self.directions_where(pos, |tile, direction| !tile.blocks(direction.reverse()));
        if open.len() == 2 {
            return Some(Tile::joining(open[0], open[1]).symbol());
        }

        let connected = self.directions_where(pos, |tile, direction| tile.connects(direction.reverse()));
        if connected.len() == 2 {
            return Some(Tile::joining(connected[0], connected[1]).symbol());
        }

        None
    }

    fn directions_where(&self, pos: Position, predicate: impl Fn(Tile, Direction) -> bool) -> Vec<Direction> {
        pos.around_me_4_with_direction()
            .filter(|(pos, dir)| self.grid.element_at(pos).is_some_and(|c| predicate(Tile::from(*c), *dir)))
            .map(|(_, dir)| dir)
            .collect()
    }

    pub fn print_time(&self) -> usize {
        self.grid.elements.iter().map(|(&pos, &v)| Tile::from(v).print_cost(pos)).sum::<usize>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_print_time() {
        let board = Board::from("F7F-.....7\n|||F..|L..\n..||FJL-..\n...LJF-..J\nL..7#L..-7\nF..JF-.F7|\n|F7#L..|||\n|||F...JLJ\n||||..---7\nLJLJL----J");

        assert_eq!(board.print_time(), 1853455);
    }
}
