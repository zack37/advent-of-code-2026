pub fn process(input: &str) -> miette::Result<String> {
    let sort_preferences = ['r', 'v', 'b', 'g', 'y', 'o'];
    let mut waypoints = "roygbv".chars().cycle();
    let _ = waypoints.next().unwrap();
    let mut input: Vec<char> = input.trim().chars().collect();
    input.sort_by_key(|&x| sort_preferences.iter().position(|&y| x == y).unwrap());
    let total = input.iter().fold(0, |acc, &waypoint| {
        acc + waypoints.position(|w| w == waypoint).unwrap() + 1
    });

    Ok(total.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rybryb", "32")]
    #[case("vrvbvg", "33")]
    #[case("groovyyoyo", "55")]
    #[case("roygbvroygbvroygbv", "103")]
    fn handles_sample_input(#[case] input: &str, #[case] expected: &str) -> miette::Result<()> {
        let result = process(input)?;

        assert_eq!(expected, result);

        Ok(())
    }
}
