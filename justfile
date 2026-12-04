fmt:
    cargo +nightly fmt --all --check

lint:
    cargo clippy --workspace

run day part:
    cargo run -p {{day}} --bin {{part}}

test day part="":
    cargo nextest run -p {{day}} {{part}}

create day:
    cargo generate --path ./daily_template --name {{day}} --destination ./days --vcs none
