use std::collections::HashMap;

use miette::{Context as _, IntoDiagnostic as _};

pub fn process(input: &str) -> miette::Result<String> {
    let mut counts: HashMap<u64, u32> = HashMap::new();

    for line in input.lines().filter(|x| !x.is_empty()) {
        let number: u64 = line
            .parse()
            .into_diagnostic()
            .context("Unable to parse number")?;
        counts.entry(number).and_modify(|e| *e += 1).or_insert(0);
    }

    let mut list = counts.iter().collect::<Vec<_>>();
    list.sort_by_key(|x| x.1);

    let top: u64 = list.iter().rev().take(3).map(|x| x.0).product();

    Ok(top.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_sample_input() -> miette::Result<()> {
        let input = include_str!("./inputs/sample.txt");
        let result = process(input)?;

        assert_eq!("186276", result);

        Ok(())
    }
}
