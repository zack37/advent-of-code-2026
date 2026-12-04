pub fn process(_input: &str) -> miette::Result<String> {
    todo!("{{project-name}} - part 1");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_sample_input() -> miette::Result<()> {
        todo!("haven't built test yet");
        let input = include_str!("./inputs/sample.txt");
        let result = process(input)?;

        assert_eq!("", result);

        Ok(())
    }
}
