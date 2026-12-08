use crate::day08::password::Password;

mod password;

fn part1(input: &str) -> String {
    let (seed, start, length) = parse_input(input);
    Password::new(seed).extend_until_length(start + length).extract(start, length)
}

fn parse_input(input: &str) -> (&str, usize, usize) {
    let lines: Vec<&str> = input.lines().collect();
    let seed = lines[0].split(": ").nth(1).unwrap();
    let start = lines[1].split(": ").nth(1).unwrap().parse::<usize>().unwrap();
    let length = lines[2].split(": ").nth(1).unwrap().parse::<usize>().unwrap();
    (seed, start, length)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolbox::daily::DailyInput;

    #[test]
    fn solves_part1_example() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn solves_part1() {
        let input = DailyInput::get(8);
        assert_eq!(part1(&input), "fhdfgshdrwgshqhd");
    }

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";
}
