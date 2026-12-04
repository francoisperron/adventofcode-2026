use crate::day04::barcode::Barcodes;

mod barcode;

fn part1(input: &str) -> usize {
    let barcodes = Barcodes::from(input);
    barcodes.required_instructions()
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

    const EXAMPLE: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
}
