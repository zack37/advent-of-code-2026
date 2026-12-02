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

    #[test]
    fn handles_sample_input() -> miette::Result<()> {
        let input = "obbvb";
        let result = process(input)?;

        assert_eq!("16", result);

        Ok(())
    }

    #[test]
    fn example_2() -> miette::Result<()> {
        let input = "roygbv";
        let result = process(input)?;

        assert_eq!("11", result);

        Ok(())
    }

    #[test]
    fn example_3() -> miette::Result<()> {
        let input = "vbgyor";
        let result = process(input)?;

        assert_eq!("30", result);
        Ok(())
    }

    #[test]
    fn example_4() -> miette::Result<()> {
        let input = "vvvvvv";
        let result = process(input)?;

        assert_eq!("35", result);
        Ok(())
    }
}
