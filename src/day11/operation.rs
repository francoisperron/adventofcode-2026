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
}
