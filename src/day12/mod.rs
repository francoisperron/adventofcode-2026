use crate::day12::room::Room;
use crate::toolbox::Direction;

mod distances;
mod doors;
mod room;

fn part1(input: &str) -> usize {
    let mut rooms = input.split("\n\n\n").map(Room::from).collect::<Vec<_>>();

    for _level in 1..=9 {
        rooms = rooms.iter().map(|room| room.next_level_room(&rooms)).collect();
    }

    let t_room = rooms.iter().find(|r| r.name == 'T').unwrap();
    t_room.distances.get(Direction::Left, Direction::Right).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolbox::daily::DailyInput;

    #[test]
    fn solves_part1_example() {
        assert_eq!(part1(EXAMPLE), 19472200);
    }

    #[test]
    fn solves_part1() {
        let input = DailyInput::get(12);
        assert_eq!(part1(&input), 809333875420282);
    }

    const EXAMPLE: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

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
