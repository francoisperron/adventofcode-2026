use crate::toolbox::Position;
use z3::ast::{Bool, Real};
use z3::{SatResult, Solver};

const AXES: [&str; 2] = ["x", "y"];

pub fn var(name: &str, axis: &str) -> Real {
    Real::new_const(format!("{name}_{axis}"))
}

pub fn int(value: isize) -> Real {
    Real::from_rational(value as i64, 1)
}

pub fn along(position: Position, axis: &str) -> isize {
    if axis == "x" { position.x } else { position.y }
}

pub struct Equations(Solver);

impl Equations {
    pub fn new() -> Self {
        Self(Solver::new())
    }

    pub fn assert(&self, constraint: impl Fn(&str) -> Bool) {
        for axis in AXES {
            self.0.assert(constraint(axis));
        }
    }

    pub fn position_of(&self, target: &str) -> Position {
        assert_eq!(self.0.check(), SatResult::Sat, "inconsistent instructions");

        let model = self.0.get_model().unwrap();
        let value = |axis: &str| {
            let (numerator, denominator) = model.eval(&var(target, axis), true).and_then(|v| v.as_rational()).unwrap();
            assert_eq!(denominator, 1, "{target}_{axis} = {numerator}/{denominator} is not an integer");
            numerator as isize
        };
        Position::new(value("x"), value("y"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_position_using_linear_equations() {
        let equations = Equations::new();
        equations.assert(|a| var("A", a).eq(int(0)));
        equations.assert(|a| (var("A", a) * int(2) - var("S", a) - var("X", a)).eq(int(0)));
        equations.assert(|a| (var("S", a) - var("X", a)).eq(int(10)));

        assert_eq!(equations.position_of("S"), Position::new(5, 5));
        assert_eq!(equations.position_of("X"), Position::new(-5, -5));
    }
}
