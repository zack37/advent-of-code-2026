pub fn process(input: &str) -> miette::Result<String> {
    let (seed, start, length) = parse(input);
    let mut seed = seed.chars().collect::<Vec<_>>();
    let min_length = start + length;
    let mut n = 1;

    while seed.len() < min_length {
        let extension: Vec<_> = seed.iter().copied().skip(n - 1).take(n).rev().collect();
        seed.extend(extension);
        n += 1;
    }

    Ok(seed[start - 1..][..length].iter().collect::<String>())
}

fn parse(input: &str) -> (&str, usize, usize) {
    let mut lines = input.lines();
    let seed_line = lines.next().unwrap();
    let start_line = lines.next().unwrap();
    let length_line = lines.next().unwrap();

    let seed = seed_line.split(": ").nth(1).unwrap();
    let start = start_line.split(": ").nth(1).unwrap().parse().unwrap();
    let length = length_line.split(": ").nth(1).unwrap().parse().unwrap();

    (seed, start, length)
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
