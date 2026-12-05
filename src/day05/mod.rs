use crate::day05::button::Buttons;

mod button;
mod button_append;
mod button_backspace;
mod button_divide;
mod button_multiply;
mod button_octal;
mod button_replace;

fn part1(input: &str) -> usize {
    let buttons = Buttons::from(input);
    buttons.sum_numbers_after_n_buttons_press(3)
}

fn part2(input: &str) -> usize {
    let buttons = Buttons::from(input);
    buttons.sum_numbers_after_any_number_of_buttons_press()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolbox::daily::DailyInput;

    #[test]
    fn solves_part1_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn solves_part1() {
        let input = DailyInput::get(5);
        assert_eq!(part1(&input), 20445);
    }

    #[test]
    fn solves_part2_example() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }

    #[test]
    fn solves_part2() {
        let input = DailyInput::get(5);
        assert_eq!(part2(&input), 40091834);
    }

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
}
