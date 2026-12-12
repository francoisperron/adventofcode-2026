use crate::day11::range::Range;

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

    pub fn as_range(&self) -> Range {
        match self {
            Condition::GreaterThan(min) => Range::new(min + 1, isize::MAX),
            Condition::LessThan(max) => Range::new(isize::MIN, max - 1),
            Self::None => Range::new(isize::MIN, isize::MAX),
        }
    }

    pub fn as_ignored_range(&self) -> Option<Range> {
        match self {
            Condition::GreaterThan(min) => Some(Range::new(isize::MIN, *min)),
            Condition::LessThan(max) => Some(Range(*max, isize::MAX)),
            Self::None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_gt_to_range() {
        let condition = Condition::GreaterThan(10);
        let range = condition.as_range();
        assert_eq!(range, Range::new(11, isize::MAX));
    }

    #[test]
    fn converts_gt_to_ignored_range() {
        let condition = Condition::GreaterThan(10);
        let range = condition.as_ignored_range();
        assert_eq!(range, Some(Range::new(isize::MIN, 10)));
    }

    #[test]
    fn converts_lt_to_range() {
        let condition = Condition::LessThan(10);
        let range = condition.as_range();
        assert_eq!(range, Range::new(isize::MIN, 9));
    }

    #[test]
    fn converts_lt_to_ignored_range() {
        let condition = Condition::LessThan(10);
        let range = condition.as_ignored_range();
        assert_eq!(range, Some(Range::new(10, isize::MAX)));
    }
}
