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

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
}
