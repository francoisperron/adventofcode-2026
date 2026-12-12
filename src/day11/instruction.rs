use crate::day11::condition::Condition;
use crate::day11::operation::Operation;
use crate::day11::range::Range;
use regex::regex;

pub struct Instruction {
    operation: Operation,
    condition: Condition,
}

impl Instruction {
    pub fn from(input: &str) -> Self {
        let parts = regex!(r"^acc = (acc|-?\d+) ([+-]) (acc|-?\d+)(?: if acc ([<>]) (-?\d+))?$")
            .captures(input)
            .unwrap();
        let operation = match &parts[2] {
            "+" => Operation::Add(parts[3].parse().unwrap()),
            _ => Operation::Subtract(parts[1].parse().unwrap()),
        };
        let condition = match &parts.get(4) {
            Some(m) if m.as_str() == "<" => Condition::LessThan(parts[5].parse().unwrap()),
            Some(m) if m.as_str() == ">" => Condition::GreaterThan(parts[5].parse().unwrap()),
            _ => Condition::None,
        };

        Instruction { operation, condition }
    }

    pub fn execute(&self, acc: isize) -> isize {
        if self.condition.blocks(acc) {
            return acc;
        }
        self.operation.run(acc)
    }

    pub fn execute_ranges(&self, ranges: &[Range]) -> Vec<Range> {
        let new_ranges = ranges.iter().flat_map(|range| self.execute_range(range)).collect();
        Range::merge(new_ranges)
    }

    fn execute_range(&self, range: &Range) -> Vec<Range> {
        let executed = self.condition.as_range().intersect(&self.operation.run_range(range));
        let ignored = self.condition.as_ignored_range().and_then(|i| range.intersect(&i));

        [executed, ignored].into_iter().flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtracts() {
        assert_eq!(Instruction::from("acc = 10 - acc").execute(1), 9);
    }

    #[test]
    fn adds() {
        assert_eq!(Instruction::from("acc = acc + 1").execute(1), 2);
    }

    #[test]
    fn adds_negative() {
        assert_eq!(Instruction::from("acc = acc + -8").execute(10), 2);
    }

    #[test]
    fn ignores_or_not_above_minimum() {
        let i = Instruction::from("acc = 10 - acc if acc > 5");
        assert_eq!(i.execute(5), 5);
        assert_eq!(i.execute(4), 4);
    }

    #[test]
    fn ignores_or_not_below_maximum() {
        let i = Instruction::from("acc = acc + 2 if acc < 10");
        assert_eq!(i.execute(9), 11);
        assert_eq!(i.execute(10), 10);
    }
}
