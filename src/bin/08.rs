advent_of_code::solution!(8);

struct Parameters {
    seed: Vec<char>,
    start: usize,
    length: usize,
}

fn parse(input: &str) -> Result<Parameters, Box<dyn std::error::Error>> {
    let mut lines = input.lines();
    let mut field = |prefix: &'static str| {
        lines
            .next()
            .and_then(|l| l.strip_prefix(prefix))
            .ok_or(format!("missing {prefix:?}"))
    };

    Ok(Parameters {
        seed: field("Seed: ")?.chars().collect(),
        start: field("Password start: ")?.parse()?,
        length: field("Password length: ")?.parse()?,
    })
}

fn find_seed_position(position: usize, seed_len: usize) -> usize {
    if position <= seed_len {
        return position;
    }

    let mut chunks_end = seed_len;
    let mut n = 0;

    while chunks_end < position {
        n += 1;
        chunks_end += n;
    }

    find_seed_position(n + (chunks_end - position), seed_len)
}

fn crack(parameters: &Parameters, offset: usize) -> String {
    let start_position = parameters.start + offset;

    (start_position..start_position + parameters.length)
        .map(|position| {
            let seed_position = find_seed_position(position, parameters.seed.len());
            parameters.seed[seed_position - 1]
        })
        .collect()
}

pub fn part_one(input: &str) -> Option<String> {
    let parameters = parse(input).unwrap();
    Some(crack(&parameters, 0))
}

pub fn part_two(input: &str) -> Option<String> {
    let parameters = parse(input).unwrap();
    Some(crack(&parameters, 100000000000000))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
