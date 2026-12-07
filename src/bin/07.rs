use std::collections::HashMap;

advent_of_code::solution!(7);

enum Description<'a> {
    At(u64, u64),
    From((i32, i32), &'a str),
    Between(&'a str, &'a str),
}

fn parse(input: &str) -> HashMap<&str, &str> {
    input
        .lines()
        .map(|line| line.split_once(" is ").unwrap())
        .collect()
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
    let locations = parse(input);

    let shovel = follow("SHOVEL", &locations);

    Some(format!("{shovel:?}"))
}

pub fn part_two(input: &str) -> Option<String> {
    let locations = parse(input);

    let x = follow("X", &locations);

    Some(format!("{x:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("(10185,13797)".to_string()));
    }
}
