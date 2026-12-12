pub enum Condition {
    GreaterThan(isize),
    LessThan(isize),
    None,
}

impl Condition {
    pub fn blocks(&self, acc: isize) -> bool {
        match self {
            Condition::GreaterThan(min) => acc <= *min,
            Condition::LessThan(max) => acc >= *max,
            Condition::None => false,
        }
    }
}
