use {{crate_name}}::part_1::process;
use miette::Context as _;

#[tracing::instrument]
fn main() -> miette::Result<()> {
    tracing_subscriber::fmt::init();

    let file = include_str!("../inputs/input.txt");
    let result = process(file).context("process part 1")?;
    println!("{result}");

    Ok(())
}
