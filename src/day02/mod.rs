fn part1(input: &str) -> usize {
    let waypoints = "roygbv";
    let waypoints_length = waypoints.len();

    input
        .chars()
        .map(|c| waypoints.find(c).unwrap())
        .fold((0, 0), |(steps, pos), cur| if pos < cur { (steps + cur - pos, cur) } else { (steps + waypoints_length + cur - pos, cur) })
        .0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolbox::daily::DailyInput;

    #[test]
    fn solves_part1_examples() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn solves_part1() {
        let input = DailyInput::get(2);
        assert_eq!(part1(&input), 3937);
    }
}

// roygbv
// 012345

// obbvb
// 14454

// pos = 0, curr = 1

// if pos < cur
//  step += cur - pos // 1 - 0 = 1
//  pos = cur

// pos = 1, cur = 4
// if pos < cur
//  step += cur - pos // 4 - 1 = 3
//  pos = cur

// pos = 4, cur = 4
// else
//   step += 6 + cur - pos // 6 + 4 - 4 = 6
//   pos = cur

// pos = 4, cur = 5
// if pos < cur
//  step += cur - pos // 5 - 4 = 1
//  pos = cur

// pos = 5, cur = 4
// else
//   step += 6 + cur - pos // 6 + 4 - 5 = 5
//   pos = cur

// 16
