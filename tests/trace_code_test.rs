#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use trace_code::trace_code::TraceCode;

    #[test]
    fn test_one_id_length() {
        let mut tc = TraceCode::new();
        let id = tc.one_id(1234);
        assert_eq!(id.to_string().len(), 20, "Generated ID should be 20 characters long");
    }

    #[test]
    pub fn test_one_id_with_newline_bytes_len() {
        let mut tc = TraceCode::new();
        let id = tc.one_id(1234);
        assert_eq!(
            format!("{id}\n").len(),
            21,
            "The byte length of an ID followed by a newline character should be 21."
        );
    }

    #[test]
    fn test_some_id_unique() {
        let mut tc = TraceCode::new();
        let raw = tc.some_id(1001, 135);
        let dst = raw.iter().collect::<HashSet<_>>().into_iter().collect::<Vec<_>>();
        assert_eq!(raw.len() == 135, dst.len() == 135, "Generated IDs should be unique");
    }

    #[test]
    fn test_valid_true() {
        let tc = TraceCode::new();
        let flag = tc.valid("31117730199660159518");
        assert!(flag, "ID should be valid");
    }

    #[test]
    fn test_valid_false() {
        let tc = TraceCode::new();
        let flag = tc.valid("41117730199660159518");
        assert!(!flag, "ID should be invalid");
    }
}
