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
