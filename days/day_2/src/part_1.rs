pub fn process(input: &str) -> miette::Result<String> {
    let mut waypoints = "roygbv".chars().cycle();
    let _ = waypoints.next().unwrap();
    let total = input.trim().chars().fold(0, |acc, waypoint| {
        acc + waypoints.position(|w| w == waypoint).unwrap() + 1
    });

    Ok(total.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", "16")]
    #[case("roygbv", "11")]
    #[case("vbgyor", "30")]
    #[case("vvvvvv", "35")]
    fn handles_sample_input(#[case] input: &str, #[case] expected: &str) -> miette::Result<()> {
        let result = process(input)?;

        assert_eq!(expected, result);

        Ok(())
    }
}
