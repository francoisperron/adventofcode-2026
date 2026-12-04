use crate::day04::barcode::{Barcode, Barcodes};

mod barcode;

fn part1(input: &str) -> usize {
    let barcodes = Barcodes::from(input);
    barcodes.required_instructions()
}

fn part2(input: &str) -> usize {
    let long_barcode = input.lines().collect::<Vec<_>>().join("");
    let barcode = Barcode::from(long_barcode.as_str());
    barcode.required_instructions()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolbox::daily::DailyInput;

    #[test]
    fn solves_part1_example() {
        assert_eq!(part1(EXAMPLE), 16)
    }

    #[test]
    fn solves_part1() {
        let input = DailyInput::get(4);
        assert_eq!(part1(&input), 8119);
    }

    #[test]
    fn solves_part2_example() {
        assert_eq!(part2(EXAMPLE_2), 16);
    }

    #[test]
    fn solves_part2() {
        let input = DailyInput::get(4);
        assert_eq!(part2(&input), 1610);
    }

    const EXAMPLE: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const EXAMPLE_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
}
