use crate::day05::button::Button;

#[derive(Debug, PartialEq, Eq)]
pub struct ButtonOctal;

impl ButtonOctal {
    pub fn default() -> ButtonOctal {
        ButtonOctal
    }
}

impl Button for ButtonOctal {
    fn press(&self, value: usize) -> usize {
        format!("{:o}", value).parse().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use crate::day05::button::Button;

    #[test]
    fn converts_value_to_octal() {
        assert_eq!(Box::<dyn Button>::from("[oct]").press(123), 173);
        assert_eq!(Box::<dyn Button>::from("[oct]").press(173), 255);
    }
}
