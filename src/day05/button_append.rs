use crate::day05::button::Button;

#[derive(Debug, PartialEq, Eq)]
pub struct ButtonAppend(usize);

impl From<&str> for ButtonAppend {
    fn from(input: &str) -> Self {
        Self(input.parse().unwrap())
    }
}

impl Button for ButtonAppend {
    fn press(&self, value: usize) -> usize {
        format!("{value}{}", self.0).parse().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use crate::day05::button::Button;

    #[test]
    fn appends_to_value() {
        assert_eq!(Box::<dyn Button>::from("[9]").press(0), 9);
        assert_eq!(Box::<dyn Button>::from("[3]").press(9), 93);
    }
}
