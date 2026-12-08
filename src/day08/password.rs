#[derive(Debug)]
pub struct Password {
    value: String,
}

impl Password {
    pub fn new(seed: &str) -> Password {
        Password { value: seed.into() }
    }

    fn extend(&mut self, step: usize) {
        let chars = self.value.chars().skip(step - 1).take(step).collect::<Vec<_>>();
        self.value.extend(chars.into_iter().rev());
    }

    pub fn extend_until_length(mut self, length: usize) -> Password {
        let mut step = 1;
        while self.value.len() < length {
            self.extend(step);
            step += 1;
        }
        self
    }

    pub fn extract(&self, start: usize, length: usize) -> String {
        self.value.chars().skip(start - 1).take(length).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extends_password() {
        let mut password = Password::new("abcde");
        password.extend(1);
        assert_eq!(password.value, "abcdea");
        password.extend(2);
        assert_eq!(password.value, "abcdeacb");
    }

    #[test]
    fn extends_until_length() {
        assert_eq!(Password::new("abcde").extend_until_length(68).value, "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc");
    }

    #[test]
    fn extracts_password() {
        assert_eq!(Password::new("abcde").extend_until_length(68).extract(60, 8), "dceacbed");
    }
}
