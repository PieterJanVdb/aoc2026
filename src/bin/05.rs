use std::collections::{HashSet, VecDeque};

advent_of_code::solution!(5);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

fn parse(input: &str) -> Vec<Button> {
    input
        .trim()
        .split(' ')
        .map(|s| match s.as_bytes() {
            [b'[', n, b']'] => Button::Append(n - b'0'),
            [b'[', b'*', n, b']'] => Button::Multiply(n - b'0'),
            [b'[', b'/', n, b']'] => Button::Divide(n - b'0'),
            [b'[', s, b'-', b'>', t, b']'] => Button::Replace(s - b'0', t - b'0'),
            b"[oct]" => Button::Octal,
            b"[bksp]" => Button::Backspace,
            _ => unreachable!(),
        })
        .collect()
}

fn perform_press(val: u64, button: Button) -> u64 {
    match button {
        Button::Append(n) => val * 10 + (n as u64),
        Button::Multiply(n) => val * (n as u64),
        Button::Divide(n) => val / (n as u64),
        Button::Replace(s, t) => val
            .to_string()
            .replace(&s.to_string(), &t.to_string())
            .parse()
            .unwrap(),
        Button::Octal => format!("{val:o}").parse().unwrap(),
        Button::Backspace => val / 10,
    }
}

fn reachable(buttons: &[Button], max_presses: usize, limit: u64) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut queue = VecDeque::from([(0, 0)]);

    while let Some((val, presses)) = queue.pop_front() {
        if presses == max_presses {
            continue;
        }
        for &button in buttons {
            let next = perform_press(val, button);
            if next < limit && seen.insert(next) {
                queue.push_back((next, presses + 1));
            }
        }
    }
    seen
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = parse(input);
    Some(reachable(&buttons, 3, u64::MAX).iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = parse(input);
    Some(reachable(&buttons, usize::MAX, 10000).iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
