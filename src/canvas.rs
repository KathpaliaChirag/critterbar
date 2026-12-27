// CLAUDE 28-12-26 :: a canvas is just a Vec of pixels. Each pixel is 0xAARRGGBB
// with the colour already multiplied by alpha ("premultiplied"), because that is
// what a layered window on Windows expects. We draw small and scale up with no
// smoothing, which is the whole trick behind crisp pixel art.

pub const CLEAR: u32 = 0;

#[derive(Clone)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

/// Opaque colour from 0xRRGGBB.
pub const fn rgb(c: u32) -> u32 {
    0xFF00_0000 | c
}

/// Colour with alpha, premultiplied.
pub fn rgba(c: u32, a: u8) -> u32 {
    let m = |v: u32| v * a as u32 / 255;
    (a as u32) << 24 | m(c >> 16 & 255) << 16 | m(c >> 8 & 255) << 8 | m(c & 255)
}

/// Standard "source over destination" for premultiplied pixels.
pub fn over(src: u32, dst: u32) -> u32 {
    let ia = 255 - (src >> 24);
    let ch = |s: u32| ((src >> s & 255) + (dst >> s & 255) * ia / 255).min(255) << s;
    ch(24) | ch(16) | ch(8) | ch(0)
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        Canvas { w, h, px: vec![CLEAR; (w.max(0) * h.max(0)) as usize] }
    }

    // CLAUDE 28-12-26 :: every write goes through here, so drawing partly off
    // screen is always safe and nothing else needs bounds checks.
    pub fn put(&mut self, x: i32, y: i32, c: u32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let i = (y * self.w + x) as usize;
            self.px[i] = over(c, self.px[i]);
        }
    }

    pub fn get(&self, x: i32, y: i32) -> u32 {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize]
        } else {
            CLEAR
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for yy in y.max(0)..(y + h).min(self.h) {
            for xx in x.max(0)..(x + w).min(self.w) {
                self.put(xx, yy, c);
            }
        }
    }

    pub fn disc(&mut self, cx: i32, cy: i32, r: i32, c: u32) {
        for y in -r..=r {
            for x in -r..=r {
                if x * x + y * y <= r * r {
                    self.put(cx + x, cy + y, c);
                }
            }
        }
    }

    /// Vertical blend between two 0xRRGGBB colours, in flat bands.
    pub fn gradient(&mut self, y: i32, h: i32, top: u32, bottom: u32) {
        for row in 0..h {
            let t = (row / 4 * 4) as u32 * 255 / h.max(1) as u32;
            let mix = |s: u32| ((top >> s & 255) * (255 - t) + (bottom >> s & 255) * t) / 255;
            self.rect(0, y + row, self.w, 1, rgb(mix(16) << 16 | mix(8) << 8 | mix(0)));
        }
    }

    /// Nearest-neighbour enlargement.
    pub fn scaled(&self, k: i32) -> Canvas {
        let mut out = Canvas::new(self.w * k, self.h * k);
        for y in 0..out.h {
            for x in 0..out.w {
                out.px[(y * out.w + x) as usize] = self.get(x / k, y / k);
            }
        }
        out
    }
}

/// A repeatable random number from two coordinates, used for soil speckles and stars.
pub fn noise(x: i32, y: i32) -> u32 {
    let mut n = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^ (n >> 16)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drawing_outside_is_ignored() {
        let mut c = Canvas::new(4, 4);
        c.rect(-10, -10, 100, 100, rgb(0xff0000));
        c.put(99, 99, rgb(1));
        assert!(c.px.iter().all(|p| *p == 0xffff_0000));
    }
    #[test]
    fn blending() {
        assert_eq!(over(rgb(0x123456), rgb(0xffffff)), rgb(0x123456));
        assert_eq!(over(CLEAR, rgb(0x123456)), rgb(0x123456));
        assert_eq!(rgba(0xffffff, 0), CLEAR);
    }
}
