use crate::day05::button::Button;

#[derive(Debug, PartialEq, Eq)]
pub struct ButtonDivide(usize);

impl From<&str> for ButtonDivide {
    fn from(input: &str) -> Self {
        Self(input[1..].parse().unwrap())
    }
}

impl Button for ButtonDivide {
    fn press(&self, value: usize) -> usize {
        value / self.0
    }
}

#[cfg(test)]
mod tests {
    use crate::day05::button::Button;

    #[test]
    fn divides_value() {
        assert_eq!(Box::<dyn Button>::from("[/7]").press(118), 16);
        assert_eq!(Box::<dyn Button>::from("[/7]").press(16), 2);
    }
}
