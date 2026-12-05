use crate::day05::button::Button;

#[derive(Debug, PartialEq, Eq)]
pub struct ButtonMultiply(usize);

impl From<&str> for ButtonMultiply {
    fn from(input: &str) -> Self {
        Self(input[1..].parse().unwrap())
    }
}

impl Button for ButtonMultiply {
    fn press(&self, value: usize) -> usize {
        value * self.0
    }
}

#[cfg(test)]
mod tests {
    use crate::day05::button::Button;

    #[test]
    fn multiplies_value() {
        assert_eq!(Box::<dyn Button>::from("[*9]").press(0), 0);
        assert_eq!(Box::<dyn Button>::from("[*11]").press(123), 1353);
    }
}
