use crate::day05::button_append::ButtonAppend;
use crate::day05::button_backspace::ButtonBackspace;
use crate::day05::button_divide::ButtonDivide;
use crate::day05::button_multiply::ButtonMultiply;
use crate::day05::button_octal::ButtonOctal;
use crate::day05::button_replace::ButtonReplace;
use itertools::Itertools;

pub struct Buttons(Vec<Box<dyn Button>>);

impl Buttons {
    pub fn sum_numbers_after_n_buttons_press(&self, n: usize) -> usize {
        (0..n)
            .map(|_| self.0.iter())
            .multi_cartesian_product()
            .map(|buttons| buttons.into_iter().fold(0, |value, button| button.press(value)))
            .unique()
            .sum()
    }

    pub fn sum_numbers_after_any_number_of_buttons_press(&self) -> usize {
        const MAX: usize = 9999;
        let mut seen = vec![false; MAX + 1];

        let mut stack = vec![0];
        seen[0] = true;

        while let Some(value) = stack.pop() {
            for button in &self.0 {
                let next_value = button.press(value);
                if next_value <= MAX && !seen[next_value] {
                    seen[next_value] = true;
                    stack.push(next_value);
                }
            }
        }

        (0..=MAX).filter(|&v| seen[v]).sum()
    }
}

impl From<&str> for Buttons {
    fn from(input: &str) -> Self {
        let buttons = input.split_whitespace().map(Box::<dyn Button>::from).collect();
        Buttons(buttons)
    }
}

pub trait Button {
    fn press(&self, value: usize) -> usize;
}

impl From<&str> for Box<dyn Button> {
    fn from(input: &str) -> Self {
        let input = input.strip_prefix('[').and_then(|s| s.strip_suffix(']')).unwrap();
        match input {
            "oct" => Box::new(ButtonOctal::default()),
            "bksp" => Box::new(ButtonBackspace::default()),
            _ if input.starts_with('*') => Box::new(ButtonMultiply::from(input)),
            _ if input.starts_with('/') => Box::new(ButtonDivide::from(input)),
            _ if input.contains("->") => Box::new(ButtonReplace::from(input)),
            _ => Box::new(ButtonAppend::from(input)),
        }
    }
}
