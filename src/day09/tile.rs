use crate::toolbox::{Direction, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Damaged,
    Empty,
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

const TRACES: [Tile; 6] = [Tile::Vertical, Tile::Horizontal, Tile::DownRight, Tile::DownLeft, Tile::UpRight, Tile::UpLeft];

impl Tile {
    pub fn from(c: char) -> Tile {
        match c {
            '#' => Tile::Damaged,
            '.' => Tile::Empty,
            '|' => Tile::Vertical,
            '-' => Tile::Horizontal,
            'F' => Tile::DownRight,
            '7' => Tile::DownLeft,
            'L' => Tile::UpRight,
            'J' => Tile::UpLeft,
            x => panic!("Unknown char: {}", x),
        }
    }

    pub fn symbol(self) -> char {
        match self {
            Tile::Damaged => '#',
            Tile::Empty => '.',
            Tile::Vertical => '|',
            Tile::Horizontal => '-',
            Tile::DownRight => 'F',
            Tile::DownLeft => '7',
            Tile::UpRight => 'L',
            Tile::UpLeft => 'J',
        }
    }

    pub fn openings(self) -> &'static [Direction] {
        match self {
            Tile::Vertical => &[Direction::Up, Direction::Down],
            Tile::Horizontal => &[Direction::Left, Direction::Right],
            Tile::DownRight => &[Direction::Down, Direction::Right],
            Tile::DownLeft => &[Direction::Down, Direction::Left],
            Tile::UpRight => &[Direction::Up, Direction::Right],
            Tile::UpLeft => &[Direction::Up, Direction::Left],
            Tile::Damaged | Tile::Empty => &[],
        }
    }

    pub fn connects(self, direction: Direction) -> bool {
        self.openings().contains(&direction)
    }

    pub fn blocks(self, direction: Direction) -> bool {
        self != Tile::Empty && !self.connects(direction)
    }

    pub fn joining(d1: Direction, d2: Direction) -> Tile {
        TRACES.iter().copied().find(|tile| d1 != d2 && tile.connects(d1) && tile.connects(d2)).unwrap()
    }

    fn print_time(self) -> usize {
        match self {
            Tile::Damaged | Tile::Empty => 0,
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::DownRight => 5,
            Tile::DownLeft => 7,
            Tile::UpRight => 11,
            Tile::UpLeft => 13,
        }
    }

    pub fn print_cost(self, pos: Position) -> usize {
        (1 + pos.y as usize + pos.x as usize * 1000) * self.print_time()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_print_cost_of_each_tile() {
        let top_corner = Position::new(0, 0);
        assert_eq!(Tile::Damaged.print_cost(top_corner), 0);
        assert_eq!(Tile::Empty.print_cost(top_corner), 0);
        assert_eq!(Tile::Vertical.print_cost(top_corner), 2);
        assert_eq!(Tile::Horizontal.print_cost(top_corner), 3);
        assert_eq!(Tile::DownRight.print_cost(top_corner), 5);
        assert_eq!(Tile::DownLeft.print_cost(top_corner), 7);
        assert_eq!(Tile::UpRight.print_cost(top_corner), 11);
        assert_eq!(Tile::UpLeft.print_cost(top_corner), 13);
    }

    #[test]
    fn calculates_print_cost_based_on_position() {
        assert_eq!(Tile::Vertical.print_cost(Position::new(1, 1)), 2004);
        assert_eq!(Tile::Vertical.print_cost(Position::new(1, 2)), 2006);
        assert_eq!(Tile::Vertical.print_cost(Position::new(2, 1)), 4004);
        assert_eq!(Tile::Vertical.print_cost(Position::new(2, 2)), 4006);
    }

    #[test]
    fn blocks_is_inverse_of_connects_for_traces() {
        for tile in TRACES {
            for direction in Direction::all() {
                assert_eq!(tile.blocks(direction), !tile.connects(direction));
            }
        }

        for direction in Direction::all() {
            assert!(Tile::Damaged.blocks(direction));
            assert!(!Tile::Empty.blocks(direction));
        }
    }

    #[test]
    fn joins_directions_into_tile() {
        assert_eq!(Tile::joining(Direction::Down, Direction::Right), Tile::DownRight);
        assert_eq!(Tile::joining(Direction::Right, Direction::Down), Tile::DownRight);

        for tile in TRACES {
            let openings = tile.openings();
            assert_eq!(Tile::joining(openings[0], openings[1]), tile);
        }
    }

    #[test]
    fn round_trips_symbols() {
        for symbol in ['#', '.', '|', '-', 'F', '7', 'L', 'J'] {
            assert_eq!(Tile::from(symbol).symbol(), symbol);
        }
    }
}
