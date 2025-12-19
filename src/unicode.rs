/// Generates an iterator over all CJK Unicode characters
pub fn cjk_characters() -> impl Iterator<Item = char> {
    // Define all CJK Unicode ranges
    let ranges: Vec<(u32, u32)> = vec![
        // CJK Unified Ideographs
        (0x4E00, 0x9FFF),
        // CJK Extension A
        (0x3400, 0x4DBF),
        // CJK Extension B
        (0x20000, 0x2A6DF),
        // CJK Extension C
        (0x2A700, 0x2B73F),
        // CJK Extension D
        (0x2B740, 0x2B81F),
        // CJK Extension E
        (0x2B820, 0x2CEAF),
        // CJK Extension F
        (0x2CEB0, 0x2EBEF),
        // CJK Compatibility Ideographs
        (0xF900, 0xFAFF),
        // CJK Compatibility Ideographs Supplement
        (0x2F800, 0x2FA1F),
    ];

    ranges
        .into_iter()
        .flat_map(|(start, end)| start..=end)
        .filter_map(|code_point| char::from_u32(code_point))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cjk_characters() {
        let chars: Vec<char> = cjk_characters().take(10).collect();
        assert!(!chars.is_empty());
        // Verify first character is in CJK range
        assert!(chars[0] as u32 >= 0x4E00);
    }
}

