pub fn process(input: &str) -> miette::Result<String> {
    let (seed, start, length) =
        parse(input).ok_or_else(|| miette::miette!("Failed to parse {input}"))?;

    let seed_len = seed.len();
    let get_n = |i: usize| (1 + usize::isqrt(8 * (i - seed_len) + 1)) / 2;
    let get_k = |i: usize, n: usize| i - seed_len - n * (n - 1) / 2;
    let get_j = |n: usize, k: usize| 2 * n - 2 - k;
    let mut password = String::new();

    for i in 0..length {
        let mut index = start + i - 1;
        let mut n = get_n(index);
        let mut k = get_k(index, n);
        let mut j = get_j(n, k);

        while j >= seed_len {
            index = j;
            n = get_n(index);
            k = get_k(index, n);
            j = get_j(n, k);
        }
        password.push_str(&seed[j..j + 1]);
    }

    Ok(password)
}

fn parse(input: &str) -> Option<(&str, usize, usize)> {
    let mut lines = input.lines();
    let parse = |s: &str| s.parse::<usize>().unwrap();
    let (_, seed) = lines.next()?.split_once(": ")?;
    let start = parse(lines.next()?.split_once(": ")?.1);
    let length = parse(lines.next()?.split_once(": ")?.1);

    Some((seed, start + 100_000_000_000_000, length))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_sample_input() -> miette::Result<()> {
        let input = include_str!("./inputs/sample.txt");
        let result = process(input)?;

        assert_eq!("edebcaac", result);

        Ok(())
    }
}
