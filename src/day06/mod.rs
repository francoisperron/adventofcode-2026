use crate::day06::connections::Lights;

mod connections;

fn part1(input: &str) -> usize {
    let lights = Lights::from(input);
    lights.middle_light_id()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolbox::daily::DailyInput;

    #[test]
    fn solves_part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn solves_part1() {
        let input = DailyInput::get(6);
        assert_eq!(part1(&input), 1009);
    }

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
}

// 7-8
// 6-9,8
// 1-4,6
// 5-7,6,2
// 9-2,4
// 3-1
// 8-3

// 4--9--2
// |  |  |
// 1--6--5
// |  |  |
// 3--8--7
