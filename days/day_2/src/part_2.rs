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

    #[test]
    fn handles_sample_input() -> miette::Result<()> {
        let input = "rybryb";
        let result = process(input)?;

        assert_eq!("32", result);

        Ok(())
    }

    #[test]
    fn example_2() -> miette::Result<()> {
        let input = "vrvbvg";
        let result = process(input)?;

        assert_eq!("33", result);

        Ok(())
    }

    #[test]
    fn example_3() -> miette::Result<()> {
        let input = "groovyyoyo";
        let result = process(input)?;

        assert_eq!("55", result);

        Ok(())
    }

    #[test]
    fn example_4() -> miette::Result<()> {
        let input = "roygbvroygbvroygbv";
        let result = process(input)?;

        assert_eq!("103", result);

        Ok(())
    }
}
