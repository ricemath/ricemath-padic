step "exact number inputs and no_std build"
cargo test --offline --locked $J --lib number::tests
cargo check --offline --locked $J --no-default-features
