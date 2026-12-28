// CLAUDE 28-12-26 :: turns the text pictures in designs.rs into pixels, and
// draws the ground of the bar. One letter is one pixel, '.' is see-through.
use crate::canvas::{noise, rgb, Canvas};
use crate::designs::{Design, DESIGNS};

/// Which entry of the design table is in use.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Theme(pub usize);

impl Theme {
    pub fn all() -> impl Iterator<Item = Theme> {
        (0..DESIGNS.len()).map(Theme)
    }
    pub fn design(self) -> &'static Design {
        &DESIGNS[self.0 % DESIGNS.len()]
    }
    pub fn next(self) -> Theme {
        Theme((self.0 + 1) % DESIGNS.len())
    }
    pub fn previous(self) -> Theme {
        Theme((self.0 + DESIGNS.len() - 1) % DESIGNS.len())
    }
    pub fn key(self) -> &'static str {
        self.design().key
    }
    pub fn from_key(s: &str) -> Option<Theme> {
        Theme::all().find(|t| t.key() == s.trim())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pose {
    Stand,
    Step1,
    Step2,
    Sleep,
    Jump,
}

pub const SPRITE_W: i32 = 12;
pub const SPRITE_H: i32 = 16;

// CLAUDE 28-12-26 :: top 13 rows are the body, the last 3 are the legs. Walking
// only swaps the legs, so each character needs one body instead of five pictures.
const LEGS_STAND: [&str; 3] = ["...dd..dd...", "...dd..dd...", "..ddd..ddd.."];
const LEGS_STEP1: [&str; 3] = ["...dd..dd...", "..dd....dd..", ".ddd....ddd."];
const LEGS_STEP2: [&str; 3] = ["....dddd....", "....dddd....", "...ddddd...."];
const LEGS_JUMP: [&str; 3] = ["..ddd..ddd..", ".dd......dd.", "............"];

fn colour(d: &Design, c: u8) -> Option<u32> {
    let [hair, light, cloth, trim, extra, legs] = d.wear;
    Some(rgb(match c {
        b'H' => hair,
        b'h' => light,
        b's' => d.skin,
        b'e' => 0x2a1c2e,
        b'E' => 0xff5a5a,
        b'c' => cloth,
        b't' => trim,
        b'x' => extra,
        b'k' => 0x6a4a4a,
        b'd' => legs,
        _ => return None,
    }))
}

/// Draws the theme's character with its top-left corner at (x, y).
pub fn hero(cv: &mut Canvas, theme: Theme, pose: Pose, x: i32, y: i32, face_left: bool) {
    let d = theme.design();
    let legs = match pose {
        Pose::Stand | Pose::Sleep => &LEGS_STAND,
        Pose::Step1 => &LEGS_STEP1,
        Pose::Step2 => &LEGS_STEP2,
        Pose::Jump => &LEGS_JUMP,
    };
    // A sleeper sinks two pixels and closes their eyes.
    let sink = if pose == Pose::Sleep { 2 } else { 0 };
    for (row, line) in d.head.iter().chain(d.body.iter()).chain(legs.iter()).enumerate() {
        if row as i32 + sink >= SPRITE_H {
            break;
        }
        for (col, mut ch) in line.bytes().take(SPRITE_W as usize).enumerate() {
            if pose == Pose::Sleep && ch == b'e' {
                ch = b'k';
            }
            if let Some(c) = colour(d, ch) {
                let col = if face_left { SPRITE_W - 1 - col as i32 } else { col as i32 };
                cv.put(x + col, y + row as i32 + sink, c);
            }
        }
    }
}

/// The ground the bar is made of: an edge in the design's colour over speckles.
/// Designs with big blocks get dripping turf like a voxel world.
pub fn ground(cv: &mut Canvas, theme: Theme, y: i32, h: i32) {
    let d = theme.design();
    cv.rect(0, y, cv.w, h, rgb(d.panel));
    for x in 0..cv.w {
        let drip = if d.block >= 8 { 1 + (noise(x / 2, 7) % 3) as i32 } else { 0 };
        cv.rect(x, y, 1, 2 + drip, rgb(d.edge));
        for row in 5..h {
            if noise(x / 2, row / 2).is_multiple_of(13) {
                cv.put(x, y + row, rgb(d.tile));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // CLAUDE 28-12-26 :: a typo in the art shifts pixels sideways, so check widths.
    #[test]
    fn every_art_row_is_twelve_wide() {
        for d in &DESIGNS {
            for row in d.head.iter().chain(d.body.iter()) {
                assert_eq!(row.len(), 12, "{}: {row}", d.key);
            }
        }
    }
    #[test]
    fn theme_keys_round_trip() {
        for t in Theme::all() {
            assert_eq!(Theme::from_key(t.key()), Some(t));
            assert_eq!(t.next().previous(), t);
        }
    }
}
