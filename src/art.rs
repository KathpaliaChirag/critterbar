// CLAUDE 28-12-26 :: the two worlds and the two characters, all typed out as
// text. One letter is one pixel, '.' is see-through. Both characters are our own:
//   Moss - a little lantern-carrying explorer in a leaf hood
//   Yuzu - a fox-eared courier with a long scarf
// To redraw one, edit the letters and run `cargo run -- preview`.
use crate::canvas::{noise, rgb, Canvas};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    Blockland,
    Sakura,
}

pub struct Palette {
    pub name: &'static str,
    pub hero: &'static str,
    pub panel: u32,
    pub edge: u32,
    pub tile: u32,
    pub active: u32,
    pub ink: u32,
    pub accent: u32,
}

impl Theme {
    pub fn next(self) -> Theme {
        match self {
            Theme::Blockland => Theme::Sakura,
            Theme::Sakura => Theme::Blockland,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Theme::Blockland => "blockland",
            Theme::Sakura => "sakura",
        }
    }
    pub fn from_key(s: &str) -> Option<Theme> {
        match s.trim() {
            "blockland" => Some(Theme::Blockland),
            "sakura" => Some(Theme::Sakura),
            _ => None,
        }
    }
    pub fn palette(self) -> Palette {
        match self {
            Theme::Blockland => Palette {
                name: "BLOCKLAND", hero: "MOSS",
                panel: 0x4a3340, edge: 0x3fbf8f, tile: 0x6b4a55, active: 0x2f8f74, ink: 0xfff3d6, accent: 0xffc857,
            },
            Theme::Sakura => Palette {
                name: "SAKURA", hero: "YUZU",
                panel: 0x1d1a3a, edge: 0xff8fbf, tile: 0x332c5e, active: 0x8a4f9e, ink: 0xffeef6, accent: 0xffd1e3,
            },
        }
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
const MOSS: [&str; 13] = [
    ".....gg.....",
    "....gGGg....",
    "...GGGGGG...",
    "..GGGGGGGG..",
    "..GGssssGG..",
    "..GsessesG..",
    "..GsssssssG.",
    "...GssssG...",
    "..bGGGGGG...",
    ".bbGtttGGs..",
    ".bbGtttGG.k.",
    "..bGGGGGG.yk",
    "...GGGGGG.k.",
];
const YUZU: [&str; 13] = [
    "..o......o..",
    "..oo....oo..",
    "..owo..owo..",
    "..oooooooo..",
    ".oooooooooo.",
    ".oosssssso..",
    ".oosessesoo.",
    "..osssssso..",
    "..rrrrrrr...",
    "rrrnnnnnns..",
    "r..nnnnnn...",
    "...nnyynn...",
    "...nnnnnn...",
];
const LEGS_STAND: [&str; 3] = ["...dd..dd...", "...dd..dd...", "..ddd..ddd.."];
const LEGS_STEP1: [&str; 3] = ["...dd..dd...", "..dd....dd..", ".ddd....ddd."];
const LEGS_STEP2: [&str; 3] = ["....dddd....", "....dddd....", "...ddddd...."];
const LEGS_JUMP: [&str; 3] = ["..ddd..ddd..", ".dd......dd.", "............"];

fn colour(theme: Theme, c: u8) -> Option<u32> {
    let moss = theme == Theme::Blockland;
    Some(rgb(match c {
        b'G' => 0x3f8f4f,
        b'g' => 0x8ed65a,
        b's' => 0xf5c9a3,
        b'e' => 0x2a1c2e,
        b't' => 0xd9b46a,
        b'b' => 0x8a5a36,
        b'k' => 0x4a3a2a,
        b'y' => 0xffd75e,
        b'o' => 0xf28c38,
        b'w' => 0xfff1e6,
        b'r' => 0xe0475b,
        b'n' => 0x2f3a78,
        b'd' => {
            if moss {
                0x5a4030
            } else {
                0x1c1c30
            }
        }
        _ => return None,
    }))
}

/// Draws the theme's character with its top-left corner at (x, y).
pub fn hero(cv: &mut Canvas, theme: Theme, pose: Pose, x: i32, y: i32, face_left: bool) {
    let body = match theme {
        Theme::Blockland => &MOSS,
        Theme::Sakura => &YUZU,
    };
    let legs = match pose {
        Pose::Stand | Pose::Sleep => &LEGS_STAND,
        Pose::Step1 => &LEGS_STEP1,
        Pose::Step2 => &LEGS_STEP2,
        Pose::Jump => &LEGS_JUMP,
    };
    // A sleeper sinks two pixels and closes their eyes.
    let sink = if pose == Pose::Sleep { 2 } else { 0 };
    for (row, line) in body.iter().chain(legs.iter()).enumerate() {
        if row as i32 + sink >= SPRITE_H {
            break;
        }
        for (col, mut ch) in line.bytes().take(SPRITE_W as usize).enumerate() {
            if pose == Pose::Sleep && ch == b'e' {
                ch = b'k';
            }
            if let Some(c) = colour(theme, ch) {
                let col = if face_left { SPRITE_W - 1 - col as i32 } else { col as i32 };
                cv.put(x + col, y + row as i32 + sink, c);
            }
        }
    }
}

/// The ground the bar is made of: turf and soil, or a night sky with a pink rail.
pub fn ground(cv: &mut Canvas, theme: Theme, y: i32, h: i32) {
    let p = theme.palette();
    cv.rect(0, y, cv.w, h, rgb(p.panel));
    for x in 0..cv.w {
        match theme {
            Theme::Blockland => {
                let drip = (noise(x / 2, 7) % 3) as i32;
                cv.rect(x, y, 1, 2 + drip, rgb(p.edge));
                cv.put(x, y, rgb(0x8ef0b0));
                for row in 5..h {
                    match noise(x / 2, row / 2) % 11 {
                        0 => cv.put(x, y + row, rgb(0x5d4150)),
                        1 => cv.put(x, y + row, rgb(0x3a2733)),
                        _ => {}
                    }
                }
            }
            Theme::Sakura => {
                cv.put(x, y, rgb(p.edge));
                cv.put(x, y + 1, rgb(0x5a3a6e));
                for row in 3..h {
                    if noise(x, row).is_multiple_of(97) {
                        cv.put(x, y + row, rgb(0x8d86c9));
                    }
                }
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
        for row in MOSS.iter().chain(YUZU.iter()).chain([LEGS_STAND, LEGS_STEP1, LEGS_STEP2, LEGS_JUMP].iter().flatten()) {
            assert_eq!(row.len(), 12, "{row}");
        }
    }
    #[test]
    fn theme_keys_round_trip() {
        for t in [Theme::Blockland, Theme::Sakura] {
            assert_eq!(Theme::from_key(t.key()), Some(t));
            assert_eq!(t.next().next(), t);
        }
    }
}
