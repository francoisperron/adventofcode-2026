use crate::day09::tile::Tile;
use crate::toolbox::{Direction, Grid, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Link {
    Unknown,
    Connected,
    Cut,
}

pub struct Trace {
    max_x: isize,
    max_y: isize,
    printable: Vec<bool>,
    links: Vec<Link>,
    parents: Vec<usize>,
    connected: usize,
    size: usize,
}

impl Trace {
    pub fn from(grid: &Grid) -> Trace {
        let cells = (grid.max_x * grid.max_y) as usize;
        let mut printable = vec![false; cells];
        for (&pos, &c) in grid.elements.iter() {
            printable[(pos.y * grid.max_x + pos.x) as usize] = c != '#';
        }
        let size = printable.iter().filter(|&&p| p).count();
        let mut trace = Trace { max_x: grid.max_x, max_y: grid.max_y, printable, links: vec![Link::Unknown; cells * 2], parents: (0..cells).collect(), connected: 0, size };

        for (&pos, &c) in grid.elements.iter() {
            let tile = Tile::from(c);
            if tile == Tile::Damaged || tile == Tile::Empty {
                continue;
            }
            for direction in Direction::all() {
                if let Some(link) = trace.link_id(pos, direction) {
                    trace.set(link, if tile.connects(direction) { Link::Connected } else { Link::Cut });
                }
            }
        }
        trace
    }

    pub fn solve(mut self) -> Trace {
        loop {
            let mut changed = false;
            for pos in self.positions().collect::<Vec<_>>() {
                let links: Vec<usize> = Direction::all().into_iter().filter_map(|d| self.link_id(pos, d)).collect();
                let connected = links.iter().filter(|&&l| self.links[l] == Link::Connected).count();
                let unknown: Vec<usize> = links.iter().copied().filter(|&l| self.links[l] == Link::Unknown).collect();

                let decisions: Vec<(usize, Link)> = if connected == 2 {
                    unknown.iter().map(|&l| (l, Link::Cut)).collect()
                } else if connected + unknown.len() == 2 {
                    unknown.iter().map(|&l| (l, Link::Connected)).collect()
                } else {
                    unknown.iter().copied().filter(|&l| self.closes_early_loop(l)).map(|l| (l, Link::Cut)).collect()
                };

                for (link, value) in decisions {
                    self.set(link, value);
                    changed = true;
                }
            }

            if !changed {
                return self;
            }
        }
    }

    pub fn connections(&self, pos: Position) -> Vec<Direction> {
        Direction::all()
            .into_iter()
            .filter(|&d| self.link_id(pos, d).is_some_and(|link| self.links[link] == Link::Connected))
            .collect()
    }

    fn set(&mut self, link: usize, value: Link) {
        if self.links[link] != Link::Unknown {
            return;
        }
        if value == Link::Connected {
            let (a, b) = self.ends(link);
            let root_a = self.root(a);
            let root_b = self.root(b);
            self.parents[root_a] = root_b;
            self.connected += 1;
        }
        self.links[link] = value;
    }

    fn closes_early_loop(&mut self, link: usize) -> bool {
        let (a, b) = self.ends(link);
        self.root(a) == self.root(b) && self.connected + 1 != self.size
    }

    fn root(&mut self, mut cell: usize) -> usize {
        while self.parents[cell] != cell {
            self.parents[cell] = self.parents[self.parents[cell]];
            cell = self.parents[cell];
        }
        cell
    }

    fn ends(&self, link: usize) -> (usize, usize) {
        let cell = link / 2;
        (cell, if link.is_multiple_of(2) { cell + 1 } else { cell + self.max_x as usize })
    }

    fn positions(&self) -> impl Iterator<Item = Position> + '_ {
        (0..self.max_y)
            .flat_map(move |y| (0..self.max_x).map(move |x| Position::new(x, y)))
            .filter(|&pos| self.index(pos).is_some())
    }

    fn index(&self, pos: Position) -> Option<usize> {
        let inbound = pos.x >= 0 && pos.x < self.max_x && pos.y >= 0 && pos.y < self.max_y;
        let index = (pos.y * self.max_x + pos.x) as usize;
        (inbound && self.printable[index]).then_some(index)
    }

    fn link_id(&self, pos: Position, direction: Direction) -> Option<usize> {
        let here = self.index(pos)?;
        let there = self.index(pos.move_towards(&direction))?;
        Some(match direction {
            Direction::Right => here * 2,
            Direction::Down => here * 2 + 1,
            Direction::Left => there * 2,
            Direction::Up => there * 2 + 1,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(trace: &Trace, x: isize, y: isize, direction: Direction) -> usize {
        trace.link_id(Position::new(x, y), direction).unwrap()
    }

    #[test]
    fn shares_one_link_between_two_neighbours() {
        let trace = Trace::from(&Grid::from("..\n.."));

        assert_eq!(link(&trace, 0, 0, Direction::Right), link(&trace, 1, 0, Direction::Left));
        assert_eq!(link(&trace, 0, 0, Direction::Down), link(&trace, 0, 1, Direction::Up));
        assert_ne!(link(&trace, 0, 0, Direction::Right), link(&trace, 0, 0, Direction::Down));
    }

    #[test]
    fn has_no_link_outside_the_grid_or_to_damaged_tiles() {
        let trace = Trace::from(&Grid::from(".#\n.."));

        assert_eq!(trace.link_id(Position::new(0, 0), Direction::Up), None);
        assert_eq!(trace.link_id(Position::new(0, 0), Direction::Left), None);
        assert_eq!(trace.link_id(Position::new(0, 0), Direction::Right), None);
        assert_eq!(trace.link_id(Position::new(1, 1), Direction::Up), None);
        assert!(trace.link_id(Position::new(0, 0), Direction::Down).is_some());
    }

    #[test]
    fn finds_the_two_cells_joined_by_a_link() {
        let trace = Trace::from(&Grid::from("...\n..."));

        assert_eq!(trace.ends(link(&trace, 1, 0, Direction::Right)), (1, 2));
        assert_eq!(trace.ends(link(&trace, 1, 0, Direction::Down)), (1, 4));
    }

    #[test]
    fn existing_tiles_fix_their_links() {
        let trace = Trace::from(&Grid::from("...\n.-.\n..."));

        assert_eq!(trace.connections(Position::new(1, 1)), vec![Direction::Right, Direction::Left]);
        assert_eq!(trace.links[link(&trace, 1, 1, Direction::Up)], Link::Cut);
        assert_eq!(trace.links[link(&trace, 1, 1, Direction::Down)], Link::Cut);
        assert_eq!(trace.links[link(&trace, 0, 0, Direction::Right)], Link::Unknown);
    }

    #[test]
    fn connects_both_links_when_only_two_are_possible() {
        let trace = Trace::from(&Grid::from("..\n..")).solve();

        assert_eq!(trace.connections(Position::new(0, 0)), vec![Direction::Right, Direction::Down]);
        assert_eq!(trace.connections(Position::new(1, 0)), vec![Direction::Down, Direction::Left]);
        assert_eq!(trace.connections(Position::new(1, 1)), vec![Direction::Up, Direction::Left]);
        assert_eq!(trace.connections(Position::new(0, 1)), vec![Direction::Up, Direction::Right]);
    }

    #[test]
    fn cuts_remaining_links_once_two_are_connected() {
        let trace = Trace::from(&Grid::from("...\n...")).solve();

        assert_eq!(trace.connections(Position::new(1, 0)), vec![Direction::Right, Direction::Left]);
        assert_eq!(trace.links[link(&trace, 1, 0, Direction::Down)], Link::Cut);
    }

    #[test]
    fn refuses_to_close_a_loop_before_every_tile_is_connected() {
        let mut trace = Trace::from(&Grid::from("....\n...."));
        let square = [link(&trace, 0, 0, Direction::Right), link(&trace, 0, 0, Direction::Down), link(&trace, 0, 1, Direction::Right)];
        for l in square {
            trace.set(l, Link::Connected);
        }

        let closing = link(&trace, 1, 0, Direction::Down);
        let extending = link(&trace, 1, 0, Direction::Right);
        assert!(trace.closes_early_loop(closing));
        assert!(!trace.closes_early_loop(extending));
    }

    #[test]
    fn allows_the_last_link_to_close_the_trace() {
        let mut trace = Trace::from(&Grid::from("..\n.."));
        for l in [link(&trace, 0, 0, Direction::Right), link(&trace, 0, 0, Direction::Down), link(&trace, 0, 1, Direction::Right)] {
            trace.set(l, Link::Connected);
        }

        assert!(!trace.closes_early_loop(link(&trace, 1, 0, Direction::Down)));
    }

    #[test]
    fn solves_into_a_single_trace_through_every_tile() {
        let mut trace = Trace::from(&Grid::from("...#..\n......\nF...F.\nL..7..\n......\n...#..")).solve();

        assert_eq!(trace.connected, trace.size);
        let positions = trace.positions().collect::<Vec<_>>();
        for &pos in positions.iter() {
            assert_eq!(trace.connections(pos).len(), 2, "{:?} is not on the trace", pos);
        }
        let first = trace.index(positions[0]).unwrap();
        let root = trace.root(first);
        for pos in positions {
            let cell = trace.index(pos).unwrap();
            assert_eq!(trace.root(cell), root);
        }
    }
}
