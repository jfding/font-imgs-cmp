use cmp_font_pics::unicode::cjk_characters;

#[test]
fn test_cjk_characters() {
    let chars: Vec<char> = cjk_characters().take(10).collect();
    assert!(!chars.is_empty());
    // Verify first character is in CJK range
    assert!(chars[0] as u32 >= 0x4E00);
}

