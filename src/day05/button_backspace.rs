use crate::day05::button::Button;

#[derive(Debug, PartialEq, Eq)]
pub struct ButtonBackspace;

impl ButtonBackspace {
    pub fn default() -> ButtonBackspace {
        ButtonBackspace
    }
}

impl Button for ButtonBackspace {
    fn press(&self, value: usize) -> usize {
        value / 10
    }
}

#[cfg(test)]
mod tests {
    use crate::day05::button::Button;

    #[test]
    fn removes_rightmost_digit_of_value() {
        assert_eq!(Box::<dyn Button>::from("[bksp]").press(26), 2);
        assert_eq!(Box::<dyn Button>::from("[bksp]").press(2), 0);
    }
}
