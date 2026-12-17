#[test]
fn theme_fixture_matches_the_original_export() {
    // FNV-1a over the file at 0ad916d69937f0c2c7a8d56dc9629dc8cf12629f.
    // The tests in themes.rs compare the generated colors with this file.
    let bytes = include_bytes!("data/theme_tokens.txt");
    let hash = bytes
        .iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, &byte| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3));
    assert_eq!(hash, 0xfb3b_9bad_5af8_e2ac);
}
