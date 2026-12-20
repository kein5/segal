//! Abbreviate identifiers, never sentences. Keep the full label for assistive
//! technology and the tooltip. Widths must come from the font used for painting.
use unicode_segmentation::UnicodeSegmentation;

/// Keep both ends, giving the start one more grapheme when the count is odd.
/// A lone ellipsis denotes a space too narrow for both ends.
pub fn middle_ellipsis(text: &str, width: f32, mut measure: impl FnMut(&str) -> f32) -> String {
    if measure(text) <= width {
        return text.into();
    }
    if measure("…") > width {
        return String::new();
    }
    let mut left = 0;
    let mut right = text.len();
    let mut available = text.graphemes(true);
    let mut best = String::from("…");
    let mut take_left = true;
    while let Some(piece) = if take_left { available.next() } else { available.next_back() } {
        if take_left {
            left += piece.len();
        } else {
            right -= piece.len();
        }
        if left == right {
            break;
        }
        if right < text.len() {
            let candidate = format!("{}…{}", &text[..left], &text[right..]);
            if measure(&candidate) > width {
                break;
            }
            best = candidate;
        }
        take_left = !take_left;
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_graphemes_and_measures_the_joined_label() {
        let fit = |s: &str, w| middle_ellipsis(s, w, |s| s.graphemes(true).count() as f32);
        assert_eq!(fit("既定のワークフロー", 6.), "既定の…ロー");
        assert_eq!(fit("model-12.bin", 7.), "mod…bin");
        assert_eq!(fit("👩‍💻長い名前か\u{3099}", 3.), "👩‍💻…か\u{3099}");
        assert_eq!(fit("abc", 2.), "…");
        assert_eq!(fit("xyz", 0.), "");
        assert_eq!(fit("short", 5.), "short");
        assert_eq!(middle_ellipsis("ab長いfile", 5., |s| s.len() as f32), "a…e");
    }
}
