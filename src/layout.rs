// CLAUDE 28-12-26 :: decides where everything sits and draws one frame of the
// bar. Drawing and clicking both use the same list of boxes, so what you see is
// always what you can click.
use crate::art::{self, Theme};
use crate::canvas::{noise, rgb, rgba, Canvas};
use crate::font;

/// Sizes in art pixels (one art pixel is 2 or 3 screen pixels).
pub const SKY: i32 = 22; // see-through strip the character walks in
pub const BAR: i32 = 26; // the solid bar
pub const TOTAL: i32 = SKY + BAR;
const TILE: i32 = 22;
const RIGHT: i32 = 128;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Start,
    Window(usize),
    Theme,
    Quit,
}

#[derive(Clone, Copy)]
pub struct Zone {
    pub target: Target,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub struct Status {
    pub time: String,
    pub date: String,
    pub cpu: u32,
    pub ram: u32,
    pub battery: Option<u32>,
}

/// The clickable boxes, left to right. Windows that do not fit are left out.
pub fn zones(width: i32, windows: usize) -> Vec<Zone> {
    let y = SKY + 2;
    let mut z = vec![Zone { target: Target::Start, x: 3, y, w: TILE, h: TILE }];
    let first = 3 + TILE + 5;
    let fits = ((width - first - RIGHT) / (TILE + 2)).max(0) as usize;
    for i in 0..windows.min(fits) {
        z.push(Zone { target: Target::Window(i), x: first + i as i32 * (TILE + 2), y, w: TILE, h: TILE });
    }
    z.push(Zone { target: Target::Theme, x: width - 26, y: y + 1, w: 10, h: 10 });
    z.push(Zone { target: Target::Quit, x: width - 13, y: y + 1, w: 10, h: 10 });
    z
}

pub fn hit(zones: &[Zone], x: i32, y: i32) -> Option<Target> {
    zones.iter().rev().find(|z| x >= z.x && x < z.x + z.w && y >= z.y && y < z.y + z.h).map(|z| z.target)
}

pub struct Frame<'a> {
    pub width: i32,
    pub theme: Theme,
    pub windows: usize,
    pub active: Option<usize>,
    pub hover: Option<Target>,
    pub status: &'a Status,
    /// X was clicked once; a second click closes.
    pub confirm_quit: bool,
    /// Counts up each frame; drives petals and fireflies.
    pub tick: u32,
}

pub fn draw(f: &Frame) -> Canvas {
    let p = f.theme.design();
    let ink = rgb(0xfff6ea);
    let mut cv = Canvas::new(f.width, TOTAL);
    art::ground(&mut cv, f.theme, SKY, BAR);

    // A few petals, snowflakes or sparks above the bar.
    for i in 0..(f.width / 60) {
        let seed = noise(i, 99);
        let x = ((seed % f.width.max(1) as u32) as i32 + (f.tick / (2 + seed % 3)) as i32) % f.width.max(1);
        let y = ((seed >> 8) as i32 + (f.tick / 5) as i32).rem_euclid(SKY);
        cv.rect(x, y, 2, 1, rgba(p.drift.1, 190));
    }

    for z in zones(f.width, f.windows) {
        let lit = f.hover == Some(z.target);
        match z.target {
            Target::Start => {
                cv.rect(z.x, z.y, z.w, z.h, rgb(if lit { p.active } else { p.tile }));
                // Four little blocks: our own start button.
                for (dx, dy) in [(5, 5), (12, 5), (5, 12), (12, 12)] {
                    cv.rect(z.x + dx, z.y + dy, 5, 5, rgb(p.accent));
                }
            }
            Target::Window(i) => {
                let on = f.active == Some(i);
                cv.rect(z.x, z.y, z.w, z.h, rgb(if on || lit { p.active } else { p.tile }));
                if on {
                    cv.rect(z.x + 6, z.y + z.h - 2, z.w - 12, 2, rgb(p.accent));
                }
            }
            Target::Theme => {
                cv.disc(z.x + 5, z.y + 5, 4, rgb(p.accent));
                cv.rect(z.x + 5, z.y + 1, 4, 9, rgb(if lit { p.edge } else { p.active }));
            }
            Target::Quit => {
                for d in 2..8 {
                    let c = if lit || f.confirm_quit { rgb(0xff6b6b) } else { ink };
                    cv.put(z.x + d, z.y + d, c);
                    cv.put(z.x + 9 - d, z.y + d, c);
                }
            }
        }
    }

    // Right side: clock and date, then the little read-outs.
    let s = f.status;
    let right = f.width - 30;
    font::text(&mut cv, right - font::width(&s.time), SKY + 6, &s.time, ink);
    font::text(&mut cv, right - font::width(&s.date), SKY + 15, &s.date, rgb(p.accent));
    let left = f.width - RIGHT + 6;
    font::text(&mut cv, left, SKY + 6, &format!("CPU {}%", s.cpu), ink);
    font::text(&mut cv, left, SKY + 15, &format!("RAM {}%", s.ram), ink);
    if let Some(b) = s.battery {
        font::text(&mut cv, left + 36, SKY + 6, &format!("BAT {b}%"), ink);
    }
    // Say which world this is while the half circle is under the pointer.
    let tip = match f.hover {
        Some(Target::Theme) => Some(format!("{} - {}", p.name, p.hero)),
        _ if f.confirm_quit => Some("CLICK X AGAIN TO CLOSE".into()),
        _ => None,
    };
    if let Some(tip) = tip {
        let x = f.width - font::width(&tip) - 6;
        cv.rect(x - 3, SKY - 11, font::width(&tip) + 6, 9, rgb(p.panel));
        font::text(&mut cv, x, SKY - 9, &tip, ink);
    }
    cv
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn click_finds_what_is_drawn() {
        let z = zones(960, 3);
        assert_eq!(hit(&z, 4, SKY + 4), Some(Target::Start));
        assert_eq!(hit(&z, 31, SKY + 4), Some(Target::Window(0)));
        assert_eq!(hit(&z, 600, 1), None);
    }
    #[test]
    fn too_many_windows_never_cover_the_clock() {
        for width in [200, 640, 960] {
            for z in zones(width, 100) {
                if matches!(z.target, Target::Window(_)) {
                    assert!(z.x + z.w <= width - RIGHT);
                }
            }
        }
    }
}
