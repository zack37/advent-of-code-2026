# First Steps
Install the following package
- just
  - `brew install just`
- cargo generate
  - `cargo install cargo-generate --locked --no-default-features --features git`

Add the sample input to `{day}/inputs/sample.txt` and run `just test {day} {part}`

When ready, add the puzzle input to `{day}/inputs/input.txt` and run `just run {day} {part}`

# Running
Use just to both test based on sample inputs:
```sh
just test {day} {part?}
```

Or run based on the puzzle input
```sh
just run {day} {part}
```
