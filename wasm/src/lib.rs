//! Numbered WebAssembly calls.
#[cfg(test)]
mod tests {
    #[test]
    fn wrong_count_clears_output() {
        let mut out = vec![1.0];
        assert!(super::call(0, &[], &mut out).is_err());
        assert!(out.is_empty());
    }
}
