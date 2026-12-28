// CLAUDE 28-12-26 :: the character, loose on the desktop. Everything is in screen
// pixels and (x, y) is the point between its feet. Desktop icons are "platforms"
// it can stand on. This file knows nothing about Windows, so it can be tested.
use crate::art::Pose;

pub const SLEEP_AFTER_MS: u64 = 60_000;
/// A pointer closer than this to the body scares it.
pub const SCARE: i32 = 90;
const RUN: i32 = 5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Platform {
    pub left: i32,
    pub right: i32,
    pub top: i32,
}

#[derive(Clone, Copy)]
enum State {
    Rest(u32),
    Run(i32),
    // Where the leap started, where it ends, what it lands on, frames done and total.
    Leap { from: (i32, i32), to: (i32, i32), land: Option<Platform>, t: i32, dur: i32 },
}

pub struct Roamer {
    pub x: i32,
    pub y: i32,
    pub face_left: bool,
    on: Option<Platform>,
    state: State,
    frame: u32,
    asleep: bool,
    seed: u32,
}

pub struct World<'a> {
    pub width: i32,
    pub floor: i32,
    /// Height of the sprite, so it never stands with its head off screen.
    pub tall: i32,
    pub platforms: &'a [Platform],
    pub cursor: (i32, i32),
    pub idle_ms: u64,
}

impl Roamer {
    pub fn new(x: i32, y: i32, seed: u32) -> Self {
        Roamer { x, y, face_left: false, on: None, state: State::Rest(20), frame: 0, asleep: false, seed: seed | 1 }
    }

    fn random(&mut self, below: u32) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed % below.max(1)
    }

    // CLAUDE 28-12-26 :: a leap is not simulated with gravity. We pick the landing
    // spot first and draw a parabola to it, so it can never miss an icon.
    fn leap(&mut self, to: (i32, i32), land: Option<Platform>) {
        let far = (to.0 - self.x).abs().max((to.1 - self.y).abs());
        self.face_left = to.0 < self.x;
        self.on = None;
        self.state = State::Leap { from: (self.x, self.y), to, land, t: 0, dur: (far / 22).clamp(12, 32) };
    }

    fn spot(w: &World, p: Platform) -> (i32, i32) {
        ((p.left + p.right) / 2, p.top.max(w.tall))
    }

    /// Jump somewhere well away from the pointer: an icon if there is one, else the floor.
    pub fn flee(&mut self, w: &World) {
        let far: Vec<Platform> = w
            .platforms
            .iter()
            .copied()
            .filter(|p| {
                let (x, y) = Self::spot(w, *p);
                (x - w.cursor.0).abs() + (y - w.cursor.1).abs() > SCARE * 3
            })
            .collect();
        if far.is_empty() {
            let away = if w.cursor.0 > self.x { -1 } else { 1 };
            let mut x = self.x + away * (250 + self.random(250) as i32);
            // Cornered: vault over the pointer to the other side.
            if x < 30 || x > w.width - 30 {
                x = self.x - away * (250 + self.random(250) as i32);
            }
            self.leap((x.clamp(30, w.width - 30), w.floor), None);
        } else {
            let p = far[self.random(far.len() as u32) as usize];
            self.leap(Self::spot(w, p), Some(p));
        }
    }

    fn choose(&mut self, w: &World) {
        if !w.platforms.is_empty() && self.random(100) < 60 {
            let p = w.platforms[self.random(w.platforms.len() as u32) as usize];
            self.leap(Self::spot(w, p), Some(p));
        } else if self.on.is_some() {
            let x = 30 + self.random((w.width - 60).max(1) as u32) as i32;
            self.leap((x, w.floor), None);
        } else {
            self.state = State::Run(30 + self.random((w.width - 60).max(1) as u32) as i32);
        }
    }

    pub fn tick(&mut self, w: &World) {
        self.frame = self.frame.wrapping_add(1);
        let body = (self.x, self.y - w.tall / 2);
        let (dx, dy) = ((body.0 - w.cursor.0) as i64, (body.1 - w.cursor.1) as i64);
        let scared = dx * dx + dy * dy < (SCARE * SCARE) as i64;
        let leaping = matches!(self.state, State::Leap { .. });
        self.asleep = !leaping && !scared && w.idle_ms >= SLEEP_AFTER_MS;
        // The icon under its feet is gone (another window came up): drop down.
        if !leaping && self.on.is_some_and(|p| !w.platforms.contains(&p)) {
            self.leap((self.x, w.floor), None);
        }
        if scared && !matches!(self.state, State::Leap { .. }) {
            self.flee(w);
        }
        if self.asleep {
            return;
        }
        match self.state {
            State::Leap { from, to, land, t, dur } => {
                let t = t + 1;
                self.x = from.0 + (to.0 - from.0) * t / dur;
                let height = 60 + (to.0 - from.0).abs() / 8;
                let arc = 4 * height * t * (dur - t) / (dur * dur);
                self.y = from.1 + (to.1 - from.1) * t / dur - arc;
                if t >= dur {
                    (self.x, self.y) = to;
                    self.on = land;
                    self.state = State::Rest(25 + self.random(70));
                } else {
                    self.state = State::Leap { from, to, land, t, dur };
                }
            }
            State::Run(target) => {
                self.y = w.floor;
                let step = (target - self.x).clamp(-RUN, RUN);
                self.face_left = step < 0;
                self.x += step;
                if self.x == target {
                    self.state = State::Rest(20 + self.random(60));
                }
            }
            State::Rest(n) => {
                if self.on.is_none() {
                    self.y = w.floor;
                }
                if n == 0 {
                    self.choose(w);
                } else {
                    self.state = State::Rest(n - 1);
                }
            }
        }
    }

    pub fn pose(&self) -> Pose {
        if self.asleep {
            return Pose::Sleep;
        }
        match self.state {
            State::Leap { .. } => Pose::Jump,
            State::Run(_) => [Pose::Step1, Pose::Stand, Pose::Step2, Pose::Stand][(self.frame / 3 % 4) as usize],
            State::Rest(_) => Pose::Stand,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ICON: Platform = Platform { left: 100, right: 148, top: 300 };
    fn world(platforms: &[Platform], cursor: (i32, i32)) -> World<'_> {
        World { width: 1920, floor: 1028, tall: 64, platforms, cursor, idle_ms: 0 }
    }
    #[test]
    fn lands_exactly_on_an_icon_and_falls_when_it_goes() {
        let mut r = Roamer::new(900, 1028, 5);
        let p = [ICON];
        r.leap(Roamer::spot(&world(&p, (1900, 0)), ICON), Some(ICON));
        for _ in 0..40 {
            r.tick(&world(&p, (1900, 0)));
            if r.pose() == Pose::Stand {
                break;
            }
        }
        assert_eq!((r.x, r.y), (124, 300));
        for _ in 0..40 {
            r.tick(&world(&[], (1900, 0)));
        }
        assert_eq!(r.y, 1028);
    }
    #[test]
    fn runs_from_the_pointer() {
        let mut r = Roamer::new(900, 1028, 9);
        for _ in 0..40 {
            r.tick(&world(&[], (900, 1000)));
        }
        assert!((r.x - 900).abs() > SCARE);
    }
    #[test]
    fn stays_on_screen() {
        let mut r = Roamer::new(10, 1028, 3);
        let p = [ICON, Platform { left: 1800, right: 1850, top: 0 }];
        for i in 0..20_000 {
            r.tick(&world(&p, (i % 1920, 1000)));
            assert!((0..=1920).contains(&r.x), "{}", r.x);
        }
    }
}
