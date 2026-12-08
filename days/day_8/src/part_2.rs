pub fn process(input: &str) -> miette::Result<String> {
    let (seed, start, length) = parse(input);
    let mut i = 60;
    let mut sequence_len = i - seed.len();

    for _ in 0..8 {
        sequence_len = step_id(sequence_len);
    }
}

fn parse(input: &str) -> (&str, usize, usize) {
    let mut lines = input.lines();
    let seed_line = lines.next().unwrap();
    let start_line = lines.next().unwrap();
    let length_line = lines.next().unwrap();

    let seed = seed_line.split(": ").nth(1).unwrap();
    let start: usize = start_line.split(": ").nth(1).unwrap().parse().unwrap();
    let length = length_line.split(": ").nth(1).unwrap().parse().unwrap();

    (seed, start + 100_000_000_000_000, length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_sample_input() -> miette::Result<()> {
        let input = include_str!("./inputs/sample.txt");
        let result = process(input)?;

        assert_eq!("dceacbed", result);

        Ok(())
    }
}
