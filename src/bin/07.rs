use std::collections::HashMap;

use z3::{SatResult, Solver, ast::Real};

advent_of_code::solution!(7);

enum Description<'a> {
    At(u64, u64),
    From((i32, i32), &'a str),
    Between(&'a str, &'a str),
}

fn parse_description(input: &'_ str) -> Description<'_> {
    if let Some(rest) = input.strip_prefix("at ") {
        let (x, y) = rest.trim().split_once(',').unwrap();
        let (x, y): (u64, u64) = (x.parse().unwrap(), y.parse().unwrap());
        return Description::At(x, y);
    } else if let Some((delta, loc)) = input.split_once(" from ") {
        let (xd, yd) = delta.split_once(',').unwrap();
        let delta: (i32, i32) = (xd.parse().unwrap(), yd.parse().unwrap());
        return Description::From(delta, loc);
    } else if let Some(rest) = input.strip_prefix("between ") {
        let (a, b) = rest.split_once(" and ").unwrap();
        return Description::Between(a, b);
    }

    panic!("invalid description")
}

fn follow(location: &'_ str, locations: &HashMap<&'_ str, &'_ str>) -> (u64, u64) {
    match parse_description(locations[location]) {
        Description::At(x, y) => (x, y),
        Description::From((xd, yd), from) => {
            let (x, y) = follow(from, locations);
            (
                x.checked_add_signed(xd as i64).unwrap(),
                y.checked_add_signed(yd as i64).unwrap(),
            )
        }
        Description::Between(a, b) => {
            let (xa, ya) = follow(a, locations);
            let (xb, yb) = follow(b, locations);

            (xa.midpoint(xb), ya.midpoint(yb))
        }
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let locations = input
        .lines()
        .map(|line| line.split_once(" is ").unwrap())
        .collect();

    let shovel = follow("SHOVEL", &locations);

    Some(format!("{shovel:?}"))
}

// Locations can be described multiple times, and many referenced locations
// have no description of their own, so they can't be traced one by one.
// Instead, every line is a linear constraint on (x, y) variables, to solve with z3.
// Reals are used because some locations (e.g. midpoints) end up at fractional coordinates.
pub fn part_two(input: &str) -> Option<String> {
    let var = |name: &str| {
        (
            Real::new_const(format!("{name}_x")),
            Real::new_const(format!("{name}_y")),
        )
    };

    let solver = Solver::new();
    for (name, description) in input.lines().map(|l| l.split_once(" is ").unwrap()) {
        let (x, y) = var(name);
        match parse_description(description) {
            Description::At(ax, ay) => {
                solver.assert(x.eq(Real::from_rational(ax as i64, 1)));
                solver.assert(y.eq(Real::from_rational(ay as i64, 1)));
            }
            Description::From((xd, yd), from) => {
                let (fx, fy) = var(from);
                solver.assert(x.eq(fx + Real::from_rational(xd as i64, 1)));
                solver.assert(y.eq(fy + Real::from_rational(yd as i64, 1)));
            }
            Description::Between(a, b) => {
                let (ax, ay) = var(a);
                let (bx, by) = var(b);
                solver.assert((x * Real::from_rational(2, 1)).eq(ax + bx));
                solver.assert((y * Real::from_rational(2, 1)).eq(ay + by));
            }
        }
    }

    assert_eq!(solver.check(), SatResult::Sat);
    let model = solver.get_model()?;
    let (x, y) = var("X");
    let (x, y) = (
        model.eval(&x, true)?.as_rational()?,
        model.eval(&y, true)?.as_rational()?,
    );

    Some(format!("{:?}", (x.0, y.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("(10185, 13797)".to_string()));
    }
}
