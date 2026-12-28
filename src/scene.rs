// CLAUDE 28-12-26 :: wallpapers painted by code at quarter size, then enlarged.
// Everything is layered back to front: sky, sun or moon, far hills, near ground,
// plants, and finally the theme's character.
use crate::art::{self, Pose, Theme};
use crate::canvas::{noise, rgb, rgba, Canvas};
use crate::designs::{Design, Drift, Orb, Prop};

pub const ZOOM: i32 = 4;

// CLAUDE 28-12-26 :: hills are two sine waves added together. Snapping x and the
// height to a grid is what turns smooth hills into stacked blocks.
fn hills(cv: &mut Canvas, base: i32, height: f32, block: i32, phase: f32, colour: u32, top: u32) {
    for x in 0..cv.w {
        let sx = (x / block * block) as f32;
        let wave = (sx / 47.0 + phase).sin() * 0.6 + (sx / 19.0 + phase * 2.0).sin() * 0.4;
        let y = (base - (wave * height) as i32) / block * block;
        cv.rect(x, y, 1, cv.h - y, rgb(colour));
        cv.rect(x, y, 1, 2, rgb(top));
    }
}

fn orb(cv: &mut Canvas, d: &Design) {
    let (kind, c) = d.orb;
    let (x, y) = (cv.w * 7 / 10, cv.h / 4);
    match kind {
        Orb::BlockSun => cv.rect(x, y - 20, 22, 22, rgb(c)),
        Orb::Sun => {
            cv.disc(x, y, 34, rgba(c, 50));
            cv.disc(x, y, 24, rgb(c));
        }
        Orb::Moon => {
            cv.disc(x, y, 30, rgba(c, 40));
            cv.disc(x, y, 22, rgb(c));
            cv.disc(x - 7, y - 5, 5, rgba(0x000000, 28));
            cv.disc(x + 8, y + 7, 3, rgba(0x000000, 28));
        }
        Orb::Planet => {
            cv.disc(x, y, 24, rgb(c));
            for dx in -40..=40 {
                let dy = dx / 4;
                cv.rect(x + dx, y + dy, 1, 3, rgba(0xffffff, 170));
            }
        }
    }
}

/// One plant, building or ornament standing with its foot at (x, y).
fn prop(cv: &mut Canvas, d: &Design, x: i32, y: i32, i: i32) {
    let (kind, a, b) = d.prop;
    let v = (noise(i, 21) % 14) as i32;
    match kind {
        Prop::BlockTree => {
            cv.rect(x, y - 16, 5, 18, rgb(b));
            cv.rect(x - 8, y - 28, 21, 12, rgb(a));
            cv.rect(x - 4, y - 34, 13, 6, rgb(a));
        }
        Prop::Blossom => {
            cv.rect(x, y - 30 - v, 4, 32 + v, rgb(b));
            for k in 0..30 {
                let px = x + (noise(i * 50 + k, 9) % 34) as i32 - 15;
                let py = y - 42 - v + (noise(i * 50 + k, 10) % 18) as i32;
                cv.disc(px, py, 3 + (noise(k, 11) % 3) as i32, rgb(if k % 3 == 0 { 0xffc2dc } else { a }));
            }
        }
        Prop::Pine => {
            cv.rect(x, y - 8, 3, 10, rgb(0x3a2a2a));
            for row in 0..30 + v {
                let half = row % 12 / 2 + row / 4;
                cv.rect(x + 1 - half, y - 38 - v + row, half * 2 + 1, 1, rgb(a));
            }
            cv.rect(x, y - 39 - v, 3, 3, rgb(b));
        }
        Prop::Tower => {
            let (w, h) = (16 + v, 34 + v * 3);
            cv.rect(x, y - h, w, h + 2, rgb(a));
            for wy in (y - h + 3..y - 2).step_by(6) {
                for wx in (x + 2..x + w - 2).step_by(5) {
                    if noise(wx, wy).is_multiple_of(3) {
                        cv.rect(wx, wy, 2, 3, rgb(b));
                    }
                }
            }
        }
        Prop::Crystal => {
            for (off, h) in [(0, 26 + v), (6, 16 + v / 2), (-6, 12 + v)] {
                for row in 0..h {
                    let half = (row / 3).min(3);
                    cv.rect(x + off - half, y - h + row, half + 1, 1, rgb(a));
                    cv.rect(x + off + 1, y - h + row, half, 1, rgb(b));
                }
            }
        }
        Prop::Lantern => {
            cv.rect(x, y - 30 - v, 2, 32 + v, rgb(b));
            cv.disc(x + 1, y - 34 - v, 10, rgba(a, 45));
            cv.rect(x - 3, y - 39 - v, 9, 10, rgb(a));
            cv.rect(x - 4, y - 41 - v, 11, 2, rgb(b));
        }
        Prop::Bamboo => {
            for (off, h) in [(0, 60 + v), (7, 44 + v), (-6, 36 + v)] {
                cv.rect(x + off, y - h, 3, h + 2, rgb(a));
                for node in (y - h..y).step_by(11) {
                    cv.rect(x + off, node, 3, 1, rgb(b));
                    cv.rect(x + off + 3, node - 2, 6, 2, rgb(b));
                }
            }
        }
        Prop::Coral => {
            let c = if i % 2 == 0 { a } else { b };
            cv.rect(x, y - 18 - v, 3, 20 + v, rgb(c));
            for (dx, h) in [(-7, 10), (6, 14)] {
                cv.rect(x + dx.min(0), y - h, dx.abs() + 2, 3, rgb(c));
                cv.rect(x + dx, y - h - 7, 3, 8, rgb(c));
            }
        }
        Prop::Gate => {
            if i % 3 == 1 {
                for px in [x - 10, x + 16] {
                    cv.rect(px, y - 34, 4, 36, rgb(a));
                }
                cv.rect(x - 17, y - 40, 44, 4, rgb(b));
                cv.rect(x - 15, y - 36, 40, 3, rgb(a));
                cv.rect(x - 11, y - 27, 32, 3, rgb(a));
            }
        }
        Prop::Palm => {
            // The trunk leans a little more the higher it goes.
            let h = 34 + v;
            for row in 0..h {
                cv.rect(x + row * row / 200, y - row, 4, 1, rgb(if row % 6 == 0 { 0x6a4a28 } else { b }));
            }
            let (tx, ty) = (x + h * h / 200 + 2, y - h);
            for step in 0..18 {
                let droop = step * step / 26;
                cv.rect(tx - step, ty + droop - 2, 2, 3, rgb(a));
                cv.rect(tx + step, ty + droop - 2, 2, 3, rgb(a));
                cv.rect(tx - step / 2, ty - step / 2 + droop / 2, 3, 2, rgb(a));
            }
            cv.disc(tx, ty + 2, 2, rgb(0x6a4a28));
        }
        Prop::Ship => {
            // Every third spot holds a small sailing boat.
            if i % 3 == 0 {
                for row in 0..9 {
                    cv.rect(x - 18 + row, y - 14 + row, 38 - row * 2, 1, rgb(a));
                }
                cv.rect(x, y - 52, 2, 38, rgb(a));
                for row in 0..28 {
                    cv.rect(x + 3, y - 48 + row, 4 + row / 2, 1, rgb(b));
                }
                for row in 6..28 {
                    cv.rect(x - 1 - row / 2, y - 48 + row, row / 2, 1, rgb(b));
                }
                cv.rect(x + 2, y - 55, 8, 4, rgb(0x3fbfbf));
            }
        }
        Prop::Cactus => {
            cv.rect(x, y - 24 - v, 5, 26 + v, rgb(a));
            cv.rect(x - 7, y - 16, 7, 3, rgb(a));
            cv.rect(x - 7, y - 24, 3, 10, rgb(a));
            cv.rect(x + 5, y - 11, 6, 3, rgb(b));
            cv.rect(x + 8, y - 20, 3, 11, rgb(b));
        }
    }
}

fn drift(cv: &mut Canvas, d: &Design) {
    let (kind, c) = d.drift;
    let amount = match kind {
        Drift::Rain | Drift::Snow | Drift::Stars => cv.w * cv.h / 500,
        _ => cv.w / 4,
    };
    for i in 0..amount {
        let x = (noise(i, 12) % cv.w as u32) as i32;
        let y = (noise(i, 13) % cv.h as u32) as i32;
        match kind {
            Drift::Petals => cv.rect(x, y, 2, 1, rgba(c, 210)),
            Drift::Fireflies => cv.rect(x, cv.h / 2 + y / 3, 1, 1, rgba(c, 230)),
            Drift::Snow => cv.rect(x, y, 1 + i % 2, 1 + i % 2, rgba(c, 190)),
            Drift::Rain => cv.rect(x, y, 1, 5, rgba(c, 70)),
            Drift::Stars => cv.put(x, y / 2, rgba(c, 90 + (noise(i, 6) % 160) as u8)),
            Drift::Bubbles => {
                let r = 1 + i % 3;
                cv.disc(x, y, r, rgba(c, 70));
                cv.put(x - r / 2, y - r / 2, rgb(c));
            }
        }
    }
}

pub fn wallpaper(theme: Theme, width: i32, height: i32) -> Canvas {
    let d = theme.design();
    let (w, h) = ((width / ZOOM).max(64), (height / ZOOM).max(64));
    let mut cv = Canvas::new(w, h);
    let ground = h * 3 / 4;
    cv.gradient(0, h, d.sky.0, d.sky.1);
    orb(&mut cv, d);
    // A second, hazier ridge behind gives the picture depth.
    hills(&mut cv, ground - 30, 22.0, d.block, 0.7 + theme.0 as f32, d.far, d.far);
    hills(&mut cv, ground - 2, 11.0, d.block, 2.9 + theme.0 as f32, d.near, d.edge);
    for i in 0..(w / 56) {
        let x = 20 + i * 56 + (noise(i, 3 + theme.0 as i32) % 20) as i32;
        // Leave the middle free for the character.
        if (x - w / 2).abs() > 28 {
            prop(&mut cv, d, x, ground + 12, i);
        }
    }
    // Foreground ground.
    let floor = ground + 14;
    cv.rect(0, floor, w, h - floor, rgb(d.panel));
    cv.rect(0, floor, w, 3, rgb(d.edge));
    for y in (floor + 3)..h {
        for x in 0..w {
            if noise(x / 4, y / 4).is_multiple_of(5) {
                cv.put(x, y, rgb(d.tile));
            }
        }
    }
    drift(&mut cv, d);
    // The hero stands in the middle, drawn three times size.
    let mut hero = Canvas::new(art::SPRITE_W, art::SPRITE_H);
    art::hero(&mut hero, theme, Pose::Stand, 0, 0, false);
    let hero = hero.scaled(3);
    let (x0, y0) = (w / 2 - hero.w / 2, floor - hero.h);
    for y in 0..hero.h {
        for x in 0..hero.w {
            cv.put(x0 + x, y0 + y, hero.get(x, y));
        }
    }
    cv
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_wallpaper_is_fully_painted() {
        for t in Theme::all() {
            let c = wallpaper(t, 640, 360);
            assert_eq!((c.w, c.h), (160, 90));
            assert!(c.px.iter().all(|p| p >> 24 == 255), "{}", t.key());
        }
    }
}
