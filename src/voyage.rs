// CLAUDE 28-12-26 :: Tidebound, the little sea game. All the rules and drawing are
// here and know nothing about Windows, so they can be tested and previewed.
// The crew, ship and serpent are original to this project.
// Units are art pixels; the window scales them up.
use crate::canvas::{noise, rgb, rgba, Canvas};
use crate::font;

pub const HEIGHT: i32 = 80;
/// Where the water starts.
pub const SEA: i32 = 62;
const HULL: i32 = 84;

// CLAUDE 28-12-26 :: each sailor is 9x12 letters. '.' is see-through.
// H hat, h hat trim, s skin, e eye, b beard/hair, c coat, t trim, x legs.
struct Sailor {
    art: [&'static str; 12],
    colours: [u32; 7], // H h s b c t x
}

const CAPTAIN: usize = 0;
const BOSUN: usize = 1;
const COOK: usize = 2;

const CREW: [Sailor; 3] = [
    // Captain Marlo: blue three-cornered hat with a feather, throws the hook.
    Sailor {
        art: [
            "......h..", ".....hh..", ".HHHHHHH.", "HHHHHHHHH", "..bsssb..", "..besEb..",
            "..bsssb..", ".cctttcc.", "scccccccs", "..ccccc..", "..xx.xx..", "..xx.xx..",
        ],
        colours: [0x2745a0, 0xffd23f, 0xc98a62, 0x3b1f14, 0x2f6fb0, 0xf4f1de, 0x23233a],
    },
    // Bosun Ottilie: big shoulders, red braid, drops the anchor on trouble.
    Sailor {
        art: [
            "...bbb...", "..bbbbb..", "..bssssbb", "..sesEsbb", "..sssss.b", ".ccccccc.",
            "sccctcccs", "sccctcccs", "s.ccccc.s", "..ttttt..", "..xx.xx..", ".xxx.xxx.",
        ],
        colours: [0x000000, 0x000000, 0x8d5a3b, 0xd1495b, 0x6a3d9a, 0xffb703, 0x2b2b2b],
    },
    // Old Fennick the cook: a pot for a hat, white beard, fishes.
    Sailor {
        art: [
            "..HHHHH..", ".hHHHHHh.", "..HHHHH..", "..sssss..", "..sesEs..", "..bbbbb..",
            ".cbbbbbc.", "sccbbbccs", "..tbbbt..", "..ttttt..", "..xx.xx..", "..xx.xx..",
        ],
        colours: [0x8d99ae, 0x5c677d, 0xf1c27d, 0xf4f4f4, 0x588157, 0xe9ecef, 0x6f4e37],
    },
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Job {
    /// Hook flying to a barrel.
    Hook,
    /// Anchor flying to the serpent.
    Anchor,
    /// Line in the water, waiting for a bite.
    Fish,
}

#[derive(Clone, Copy)]
struct Action {
    job: Job,
    x: i32,
    t: i32,
    dur: i32,
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct Score {
    pub gold: u32,
    pub fish: u32,
    pub serpents: u32,
}

pub struct Voyage {
    pub width: i32,
    pub score: Score,
    /// Left edge of the ship.
    pub ship: i32,
    heading: i32,
    actions: [Option<Action>; 3],
    pub barrel: Option<i32>,
    /// Position and hits left.
    pub serpent: Option<(i32, u32)>,
    message: (String, u32),
    bang: u32,
    tick: u32,
    seed: u32,
}

impl Voyage {
    pub fn new(width: i32, seed: u32, score: Score) -> Self {
        Voyage {
            width, score, ship: width / 3, heading: 1, actions: [None; 3], barrel: None, serpent: None,
            message: ("CLICK BARRELS - WATER TO FISH - RIGHT CLICK SHIP TO LEAVE".into(), 200),
            bang: 0, tick: 0, seed: seed | 1,
        }
    }

    fn random(&mut self, below: i32) -> i32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed % below.max(1) as u32) as i32
    }

    fn say(&mut self, text: &str) {
        self.message = (text.into(), 90);
    }

    fn bob(&self, x: i32) -> i32 {
        // A slow triangle wave: -1, 0, 1, 0.
        [0, 1, 1, 0, 0, -1, -1, 0][((self.tick / 5 + x as u32 / 24) % 8) as usize]
    }

    fn deck(&self) -> i32 {
        SEA - 8 + self.bob(self.ship)
    }

    fn seat(&self, who: usize) -> i32 {
        self.ship + [50, 28, 8][who]
    }

    pub fn on_ship(&self, x: i32, y: i32) -> bool {
        (self.ship..self.ship + HULL).contains(&x) && (SEA - 48..SEA + 8).contains(&y)
    }

    /// A left click at (x, y).
    pub fn click(&mut self, x: i32, y: i32) {
        if self.serpent.is_some_and(|(s, _)| (x - s).abs() < 16 && y > SEA - 30) {
            self.start(BOSUN, Job::Anchor, x, 16);
        } else if self.barrel.is_some_and(|b| (x - b).abs() < 10 && y > SEA - 16) {
            self.start(CAPTAIN, Job::Hook, x, 20);
        } else if self.on_ship(x, y) {
            self.bang = 30;
            self.say("YO HO!");
        } else if y >= SEA - 4 {
            let wait = 40 + self.random(80);
            self.start(COOK, Job::Fish, x, wait);
        }
    }

    fn start(&mut self, who: usize, job: Job, x: i32, dur: i32) {
        if self.actions[who].is_none() {
            self.actions[who] = Some(Action { job, x, t: 0, dur });
        }
    }

    pub fn step(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        self.message.1 = self.message.1.saturating_sub(1);
        self.bang = self.bang.saturating_sub(1);

        // The ship drifts, and holds still while somebody is busy.
        if self.tick.is_multiple_of(3) && self.actions.iter().all(Option::is_none) {
            self.ship += self.heading;
            if self.ship <= 0 || self.ship + HULL >= self.width {
                self.heading = -self.heading;
                self.ship = self.ship.clamp(0, (self.width - HULL).max(0));
            }
        }

        match self.barrel {
            None if self.tick % 250 == 100 => self.barrel = Some(20 + self.random(self.width - 40)),
            Some(b) if self.tick.is_multiple_of(6) => self.barrel = (b > 0).then_some(b - 1),
            _ => {}
        }
        if self.serpent.is_none() && self.tick % 1300 == 900 {
            let x = 20 + self.random(self.width - 40);
            self.serpent = Some((x, 3));
            self.say("SERPENT! CLICK IT!");
        }
        // It gets bored and dives if nobody answers.
        if self.serpent.is_some() && self.tick % 1300 == 500 {
            self.serpent = None;
        }

        for who in 0..3 {
            let Some(mut a) = self.actions[who] else { continue };
            a.t += 1;
            if a.t < a.dur {
                self.actions[who] = Some(a);
                continue;
            }
            self.actions[who] = None;
            match a.job {
                Job::Hook => {
                    if self.barrel.take().is_some() {
                        let gold = 5 + self.random(20) as u32;
                        self.score.gold += gold;
                        self.say(&format!("HAULED IN {gold} GOLD"));
                    }
                }
                Job::Anchor => {
                    if let Some((x, hp)) = self.serpent {
                        if hp <= 1 {
                            self.serpent = None;
                            self.score.serpents += 1;
                            self.score.gold += 50;
                            self.bang = 40;
                            self.say("SERPENT GONE! 50 GOLD");
                        } else {
                            self.serpent = Some((x, hp - 1));
                        }
                    }
                }
                Job::Fish => {
                    self.score.fish += 1;
                    let kind = ["A SARDINE", "A PUFFER", "A FINE TUNA", "AN OLD BOOT"][self.random(4) as usize];
                    self.say(&format!("FENNICK CAUGHT {kind}"));
                }
            }
        }
    }

    pub fn draw(&self) -> Canvas {
        let mut cv = Canvas::new(self.width, HEIGHT);
        self.draw_ship(&mut cv);
        if let Some((x, hp)) = self.serpent {
            self.draw_serpent(&mut cv, x, hp);
        }
        if let Some(b) = self.barrel {
            let y = SEA - 6 + self.bob(b);
            cv.rect(b - 4, y, 9, 9, rgb(0x8a5a2b));
            cv.rect(b - 4, y + 2, 9, 1, rgb(0x3d3d3d));
            cv.rect(b - 4, y + 6, 9, 1, rgb(0x3d3d3d));
            if self.tick % 20 < 10 {
                cv.put(b + 5, y - 2, rgb(0xffe066));
                cv.put(b - 5, y - 1, rgb(0xffe066));
            }
        }
        self.draw_sea(&mut cv);
        self.draw_actions(&mut cv);
        self.draw_words(&mut cv);
        cv
    }

    fn draw_ship(&self, cv: &mut Canvas) {
        let (x, deck) = (self.ship, self.deck());
        // Mast and a patched sail with a golden fish on it.
        cv.rect(x + 42, deck - 40, 2, 40, rgb(0x5a3a1e));
        for row in 0..24 {
            let belly = 4 - (row - 12_i32).abs() / 3;
            cv.rect(x + 28 - belly, deck - 36 + row, 30 + belly * 2, 1, rgb(if row % 8 < 4 { 0xf4ead5 } else { 0xe8d9b5 }));
        }
        cv.disc(x + 40, deck - 24, 4, rgb(0xf2a900));
        for i in 0..4 {
            cv.rect(x + 45 + i, deck - 24 - i, 1, i * 2 + 1, rgb(0xf2a900));
        }
        cv.put(x + 38, deck - 25, rgb(0x20202a));
        // Pennant.
        let wave = (self.tick / 6 % 2) as i32;
        for i in 0..12 {
            cv.rect(x + 44 + i, deck - 42 + (i / 3 + wave) % 2, 1, 4 - i / 4, rgb(0x2a9d8f));
        }
        // The sailors stand on deck.
        for (who, sailor) in CREW.iter().enumerate() {
            let busy = self.actions[who].is_some();
            let hop = if busy || self.bang > 0 { i32::from(self.tick % 8 < 4) * 2 } else { 0 };
            self.draw_sailor(cv, sailor, self.seat(who), deck - 12 - hop);
        }
        // Hull: wider at the top, raised at both ends.
        for row in 0..14 {
            let inset = row * row / 14;
            let c = if row == 0 { 0xc98a4b } else if row % 4 == 0 { 0x5b3418 } else { 0x7a4a24 };
            cv.rect(x + inset, deck + row, HULL - inset * 2, 1, rgb(c));
        }
        cv.rect(x, deck - 6, 6, 6, rgb(0x7a4a24));
        cv.rect(x + HULL - 9, deck - 4, 9, 4, rgb(0x7a4a24));
        for port in [18, 38, 58] {
            cv.disc(x + port, deck + 6, 2, rgb(0x2b1a0e));
        }
        // Lantern at the stern.
        cv.rect(x + 2, deck - 10, 3, 4, rgb(0xffd166));
        cv.disc(x + 3, deck - 8, 5, rgba(0xffd166, 50));
    }

    fn draw_sailor(&self, cv: &mut Canvas, s: &Sailor, x0: i32, y0: i32) {
        let [hat, trim, skin, hair, coat, stripe, legs] = s.colours;
        for (y, row) in s.art.iter().enumerate() {
            for (x, ch) in row.bytes().enumerate() {
                let c = match ch {
                    b'H' => hat,
                    b'h' => trim,
                    b's' => skin,
                    b'b' => hair,
                    b'c' => coat,
                    b't' => stripe,
                    b'x' => legs,
                    // Eyes blink now and then.
                    b'e' | b'E' => if self.tick % 90 < 4 { skin } else { 0x14141c },
                    _ => continue,
                };
                cv.put(x0 + x as i32, y0 + y as i32, rgb(c));
            }
        }
    }

    fn draw_serpent(&self, cv: &mut Canvas, x: i32, hp: u32) {
        let y = SEA - 18 + self.bob(x) * 2;
        let green = rgb(0x3a9d5d);
        // Two humps behind, then neck and head.
        cv.disc(x + 26, SEA + 2, 8, green);
        cv.disc(x + 42, SEA + 4, 6, green);
        cv.rect(x - 2, y, 8, SEA - y + 4, green);
        cv.disc(x, y, 8, green);
        cv.rect(x - 13, y - 2, 10, 6, green);
        cv.rect(x - 13, y + 2, 10, 1, rgb(0x14301f));
        cv.put(x - 10, y + 3, rgb(0xffffff));
        cv.put(x - 6, y + 3, rgb(0xffffff));
        cv.rect(x - 3, y - 4, 2, 2, rgb(0xffe066));
        for i in 0..3 {
            cv.rect(x + 3 + i * 2, y - 9 + i * 5, 3, 3, rgb(0xf4a261));
        }
        for i in 0..hp as i32 {
            cv.rect(x - 8 + i * 6, y - 15, 4, 3, rgb(0xe63946));
        }
    }

    fn draw_sea(&self, cv: &mut Canvas) {
        for x in 0..self.width {
            let top = SEA + self.bob(x) + self.bob(x + 72) / 2;
            cv.put(x, top, rgba(0xe0fbfc, 235));
            cv.rect(x, top + 1, 1, 5, rgba(0x2a7fb8, 200));
            cv.rect(x, top + 6, 1, HEIGHT - top - 6, rgba(0x145277, 225));
            if noise((x + self.tick as i32 / 8) / 3, 7).is_multiple_of(11) {
                cv.put(x, top + 8, rgba(0x9ad1e8, 180));
            }
        }
    }

    // CLAUDE 28-12-26 :: thrown things are a straight line plus a hump, and the
    // rope is just dots from the sailor's hand to wherever the thing is now.
    fn draw_actions(&self, cv: &mut Canvas) {
        for (who, a) in self.actions.iter().enumerate() {
            let Some(a) = a else { continue };
            let from = (self.seat(who) + 8, self.deck() - 5);
            let flight = if a.job == Job::Fish { a.t.min(12) * a.dur / 12 } else { a.t };
            let x = from.0 + (a.x - from.0) * flight / a.dur;
            let arc = 4 * 26 * flight * (a.dur - flight) / (a.dur * a.dur);
            let y = from.1 + (SEA - from.1) * flight / a.dur - arc;
            for i in 0..=16 {
                cv.put(from.0 + (x - from.0) * i / 16, from.1 + (y - from.1) * i / 16, rgb(0xd9c7a0));
            }
            match a.job {
                Job::Hook => {
                    cv.rect(x - 2, y - 2, 5, 2, rgb(0xced4da));
                    cv.rect(x - 2, y, 1, 3, rgb(0xced4da));
                    cv.rect(x + 2, y, 1, 3, rgb(0xced4da));
                }
                Job::Anchor => {
                    cv.rect(x - 1, y - 5, 3, 10, rgb(0x495057));
                    cv.rect(x - 4, y - 3, 9, 2, rgb(0x495057));
                    cv.rect(x - 5, y + 2, 11, 3, rgb(0x495057));
                }
                Job::Fish => cv.disc(x, y + self.bob(x), 2, rgb(0xe63946)),
            }
        }
    }

    fn draw_words(&self, cv: &mut Canvas) {
        let s = self.score;
        let tally = format!("GOLD {}  FISH {}  SERPENTS {}", s.gold, s.fish, s.serpents);
        label(cv, self.width - font::width(&tally) - 8, 4, &tally);
        if self.message.1 > 0 {
            label(cv, (self.width - font::width(&self.message.0)) / 2, 14, &self.message.0);
        }
    }
}

fn label(cv: &mut Canvas, x: i32, y: i32, text: &str) {
    cv.rect(x - 3, y - 2, font::width(text) + 6, 9, rgba(0x0b132b, 190));
    font::text(cv, x, y, text, rgb(0xfff3b0));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(v: &mut Voyage, frames: u32) {
        for _ in 0..frames {
            v.step();
        }
    }

    #[test]
    fn hauling_a_barrel_pays() {
        let mut v = Voyage::new(640, 3, Score::default());
        v.barrel = Some(400);
        v.click(400, SEA);
        run(&mut v, 25);
        assert!(v.score.gold >= 5 && v.barrel.is_none());
    }

    #[test]
    fn serpent_needs_three_anchors() {
        let mut v = Voyage::new(640, 3, Score::default());
        v.serpent = Some((500, 3));
        for _ in 0..3 {
            v.click(500, SEA - 10);
            run(&mut v, 17);
        }
        assert_eq!((v.serpent, v.score.serpents), (None, 1));
    }

    #[test]
    fn ship_never_leaves_the_screen() {
        let mut v = Voyage::new(300, 8, Score::default());
        for _ in 0..5000 {
            v.step();
            assert!(v.ship >= 0 && v.ship + HULL <= 300);
            v.draw();
        }
    }
}
