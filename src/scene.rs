// CLAUDE 28-12-26 :: wallpapers painted by code at quarter size, then enlarged.
// Everything is layered back to front: sky, sun or moon, far hills, near ground,
// plants, and finally the theme's character.
use crate::art::{self, Pose, Theme};
use crate::canvas::{noise, rgb, rgba, Canvas};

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

pub fn wallpaper(theme: Theme, width: i32, height: i32) -> Canvas {
    let (w, h) = ((width / ZOOM).max(64), (height / ZOOM).max(64));
    let mut cv = Canvas::new(w, h);
    let ground = h * 3 / 4;
    match theme {
        Theme::Blockland => {
            cv.gradient(0, h, 0x3b3f7a, 0xffb38a);
            cv.rect(w * 7 / 10, h / 6, 22, 22, rgb(0xffe08a));
            for i in 0..6 {
                let x = (noise(i, 1) % w as u32) as i32;
                let y = h / 10 + (noise(i, 2) % (h as u32 / 4)) as i32;
                cv.rect(x, y, 28, 6, rgba(0xffffff, 150));
                cv.rect(x + 6, y - 4, 14, 4, rgba(0xffffff, 150));
            }
            hills(&mut cv, ground - 26, 18.0, 8, 0.7, 0x6f5f8f, 0x8c7aa8);
            hills(&mut cv, ground - 4, 12.0, 6, 2.9, 0x2f7f68, 0x3fbf8f);
            for y in (ground + 6)..h {
                for x in 0..w {
                    let soil = [0x4a3340, 0x4a3340, 0x5d4150, 0x3a2733][(noise(x / 4, y / 4) % 4) as usize];
                    cv.put(x, y, rgb(soil));
                }
            }
            cv.rect(0, ground + 6, w, 4, rgb(0x3fbf8f));
            // Block trees.
            for i in 0..(w / 70) {
                let x = 30 + i * 70 + (noise(i, 3) % 20) as i32;
                if (x - w / 2).abs() < 30 {
                    continue;
                }
                cv.rect(x, ground - 14, 5, 20, rgb(0x6b4a2f));
                cv.rect(x - 8, ground - 26, 21, 12, rgb(0x2f8f5a));
                cv.rect(x - 4, ground - 32, 13, 6, rgb(0x46b06c));
            }
        }
        Theme::Sakura => {
            cv.gradient(0, h, 0x0e0b26, 0x6b3a6e);
            for i in 0..(w * h / 700) {
                let x = (noise(i, 4) % w as u32) as i32;
                let y = (noise(i, 5) % (h as u32 / 2)) as i32;
                cv.put(x, y, rgba(0xffffff, 90 + (noise(i, 6) % 160) as u8));
            }
            let (mx, my) = (w * 7 / 10, h / 4);
            cv.disc(mx, my, 34, rgba(0xfff3d0, 40));
            cv.disc(mx, my, 26, rgb(0xfff3d0));
            cv.disc(mx - 8, my - 6, 5, rgb(0xeeddb8));
            cv.disc(mx + 9, my + 8, 3, rgb(0xeeddb8));
            hills(&mut cv, ground - 24, 20.0, 2, 4.2, 0x2a2152, 0x3d3170);
            // Town lights in the valley.
            for i in 0..(w / 5) {
                let x = (noise(i, 7) % w as u32) as i32;
                let y = ground - 16 + (noise(i, 8) % 18) as i32;
                cv.rect(x, y, 2, 2, rgb(0xffc46b));
            }
            hills(&mut cv, ground + 6, 8.0, 2, 1.3, 0x15102e, 0xff8fbf);
            // A blossom tree on the left.
            let tx = w / 6;
            cv.rect(tx, ground - 36, 7, 46, rgb(0x3a2233));
            for i in 0..90 {
                let x = tx + (noise(i, 9) % 70) as i32 - 32;
                let y = ground - 58 + (noise(i, 10) % 30) as i32;
                let pink = [0xff8fbf, 0xffb7d5, 0xe56aa4][(i % 3) as usize];
                cv.disc(x, y, 3 + (noise(i, 11) % 4) as i32, rgb(pink));
            }
            for i in 0..(w / 4) {
                let x = (noise(i, 12) % w as u32) as i32;
                let y = (noise(i, 13) % h as u32) as i32;
                cv.rect(x, y, 2, 1, rgba(0xffc2da, 210));
            }
        }
    }
    // The hero stands in the middle of the ground, drawn double size.
    let mut hero = Canvas::new(art::SPRITE_W, art::SPRITE_H);
    art::hero(&mut hero, theme, Pose::Stand, 0, 0, false);
    let hero = hero.scaled(2);
    let top = (0..h).find(|y| {
        let c = cv.get(w / 2, *y);
        *y > h / 2 && (c == rgb(0x3fbf8f) || c == rgb(0xff8fbf))
    });
    let y0 = top.unwrap_or(ground) - hero.h;
    for y in 0..hero.h {
        for x in 0..hero.w {
            cv.put(w / 2 - hero.w / 2 + x, y0 + y, hero.get(x, y));
        }
    }
    cv
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wallpaper_is_fully_painted() {
        for t in [Theme::Blockland, Theme::Sakura] {
            let c = wallpaper(t, 640, 360);
            assert_eq!((c.w, c.h), (160, 90));
            assert!(c.px.iter().all(|p| p >> 24 == 255));
        }
    }
}
