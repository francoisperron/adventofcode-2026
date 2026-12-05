use crate::day05::button::Button;

#[derive(Debug, PartialEq, Eq)]
pub struct ButtonReplace(String, String);

impl From<&str> for ButtonReplace {
    fn from(input: &str) -> Self {
        let (from, to) = input.split_once("->").unwrap();
        Self(from.to_owned(), to.to_owned())
    }
}

impl Button for ButtonReplace {
    fn press(&self, value: usize) -> usize {
        format!("{}", value).replace(&self.0, &self.1).parse().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use crate::day05::button::Button;

    #[test]
    fn replaces_a_with_b_in_value() {
        assert_eq!(Box::<dyn Button>::from("[1->8]").press(101), 808);
        assert_eq!(Box::<dyn Button>::from("[0->8]").press(0), 8);
        assert_eq!(Box::<dyn Button>::from("[01->02]").press(10101), 10202);
        assert_eq!(Box::<dyn Button>::from("[12->3]").press(1212), 33);
    }
}
