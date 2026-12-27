// CLAUDE 28-12-26 :: our own 3x5 font. Each glyph is five rows of three bits,
// written as five octal digits, so "A" = 2,5,7,5,5. Drawing our own letters
// avoids GDI text, which does not mix well with transparent windows.
use crate::canvas::Canvas;

pub const W: i32 = 4; // 3 wide + 1 gap
pub const H: i32 = 5;

pub fn glyph(c: char) -> u16 {
    match c.to_ascii_uppercase() {
        'A' => 0o25755, 'B' => 0o65656, 'C' => 0o34443, 'D' => 0o65556, 'E' => 0o74647,
        'F' => 0o74644, 'G' => 0o34553, 'H' => 0o55755, 'I' => 0o72227, 'J' => 0o11152,
        'K' => 0o55655, 'L' => 0o44447, 'M' => 0o57755, 'N' => 0o65555, 'O' => 0o25552,
        'P' => 0o65644, 'Q' => 0o25563, 'R' => 0o65655, 'S' => 0o34216, 'T' => 0o72222,
        'U' => 0o55557, 'V' => 0o55552, 'W' => 0o55775, 'X' => 0o55255, 'Y' => 0o55222,
        'Z' => 0o71247, '0' => 0o75557, '1' => 0o26227, '2' => 0o61247, '3' => 0o61216,
        '4' => 0o55711, '5' => 0o74616, '6' => 0o34757, '7' => 0o71222, '8' => 0o75757,
        '9' => 0o75716, ':' => 0o02020, '%' => 0o51245, '-' => 0o00700, '.' => 0o00002,
        '+' => 0o02720, '/' => 0o11244, '!' => 0o22202, '?' => 0o61202, _ => 0,
    }
}

pub fn text(cv: &mut Canvas, x: i32, y: i32, s: &str, colour: u32) {
    for (i, ch) in s.chars().enumerate() {
        let g = glyph(ch);
        for row in 0..H {
            for col in 0..3 {
                if g >> ((4 - row) * 3 + (2 - col)) & 1 == 1 {
                    cv.put(x + i as i32 * W + col, y + row, colour);
                }
            }
        }
    }
}

pub fn width(s: &str) -> i32 {
    (s.chars().count() as i32 * W - 1).max(0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_letter_and_digit_has_a_shape() {
        for c in ('A'..='Z').chain('0'..='9') {
            assert_ne!(super::glyph(c), 0, "{c}");
        }
    }
}
