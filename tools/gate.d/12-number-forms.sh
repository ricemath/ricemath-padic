step "exact number inputs and no_std build"
cargo test --offline --locked $J --lib number::tests
cargo check --offline --locked $J --no-default-features
step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
