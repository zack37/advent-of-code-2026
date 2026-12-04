pub fn process(input: &str) -> miette::Result<String> {
    let mut counts = 0;

    for code in input.lines() {
        tracing::info!("## {code}");
        let max_len = code.len();
        'chunklen: for chunk in 1..=max_len {
            let mut pattern = code[0..chunk].chars().collect::<Vec<_>>();
            let mut indices = (0..pattern.len()).into_iter().cycle();
            for c in code.chars() {
                let current_index = indices.next().unwrap();
                if c == '?' {
                    continue;
                }
                let pattern_char = pattern[current_index];
                if pattern_char == '?' {
                    pattern[current_index] = c;
                    continue;
                }
                if pattern_char != c {
                    continue 'chunklen;
                }
            }

            counts += pattern.len();
            break;
        }
    }

    Ok(counts.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_sample_input() -> miette::Result<()> {
        let input = include_str!("./inputs/sample.txt");
        let result = process(input)?;

        assert_eq!("16", result);

        Ok(())
    }
}
