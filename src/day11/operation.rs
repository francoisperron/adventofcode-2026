use crate::day11::range::Range;

pub enum Operation {
    Add(isize),
    Subtract(isize),
}

impl Operation {
    pub fn run(&self, acc: isize) -> isize {
        match self {
            Operation::Add(value) => acc + value,
            Operation::Subtract(value) => value - acc,
        }
    }

    pub fn run_range(&self, range: &Range) -> Range {
        match self {
            Operation::Add(value) => Range::new(range.0 - value, range.1 - value),
            Operation::Subtract(value) => Range::new(value - range.1, value - range.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_on_range() {
        let inverted = Operation::Add(2).run_range(&Range::new(1, 5));

        assert_eq!(inverted, Range::new(1 - 2, 5 - 2));
    }

    #[test]
    fn subtracts_on_range() {
        let inverted = Operation::Subtract(2).run_range(&Range::new(1, 5));

        assert_eq!(inverted, Range::new(2 - 5, 2 - 1));
    }
}
