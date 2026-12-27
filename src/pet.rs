// CLAUDE 28-12-26 :: the character is a small state machine ticked 20 times a
// second: walk to a target, rest, pick a new one. It walks over to whichever
// window you switch to, jumps when clicked and sleeps when you step away.
use crate::art::{Pose, SPRITE_W};

pub const SLEEP_AFTER_MS: u64 = 60_000;

pub struct Pet {
    pub x: i32,
    pub face_left: bool,
    target: i32,
    rest: u32,
    jump: u32,
    step: u32,
    asleep: bool,
    seed: u32,
}

impl Pet {
    pub fn new(x: i32, seed: u32) -> Self {
        Pet { x, face_left: false, target: x, rest: 20, jump: 0, step: 0, asleep: false, seed: seed | 1 }
    }

    // CLAUDE 28-12-26 :: xorshift: three shifts give good-enough randomness
    // for where a cartoon should walk next, with no crate needed.
    fn random(&mut self, below: u32) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed % below.max(1)
    }

    pub fn go_to(&mut self, x: i32) {
        self.target = x;
        self.rest = 0;
    }

    pub fn jump(&mut self) {
        self.jump = 12;
    }

    pub fn tick(&mut self, width: i32, idle_ms: u64) {
        let max = (width - SPRITE_W).max(0);
        self.asleep = idle_ms >= SLEEP_AFTER_MS && self.jump == 0;
        if self.jump > 0 {
            self.jump -= 1;
        }
        if self.asleep {
            return;
        }
        self.target = self.target.clamp(0, max);
        if self.x != self.target {
            self.face_left = self.target < self.x;
            self.x += (self.target - self.x).signum();
            self.step += 1;
        } else if self.rest > 0 {
            self.rest -= 1;
        } else {
            self.rest = 40 + self.random(120);
            self.target = self.random(max as u32 + 1) as i32;
        }
        self.x = self.x.clamp(0, max);
    }

    /// How far above the ground, in art pixels: a little arc while jumping.
    pub fn lift(&self) -> i32 {
        let t = self.jump as i32;
        t * (12 - t) / 5
    }

    pub fn pose(&self) -> Pose {
        if self.asleep {
            Pose::Sleep
        } else if self.jump > 0 {
            Pose::Jump
        } else if self.x != self.target {
            [Pose::Step1, Pose::Stand, Pose::Step2, Pose::Stand][(self.step / 3 % 4) as usize]
        } else {
            Pose::Stand
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_leaves_the_bar() {
        let mut p = Pet::new(5000, 42);
        for _ in 0..20_000 {
            p.tick(300, 0);
            assert!((0..=300 - SPRITE_W).contains(&p.x));
        }
    }
    #[test]
    fn walks_to_target_sleeps_and_jumps() {
        let mut p = Pet::new(0, 1);
        p.go_to(30);
        for _ in 0..30 {
            p.tick(300, 0);
        }
        assert_eq!(p.x, 30);
        p.tick(300, SLEEP_AFTER_MS);
        assert_eq!(p.pose(), Pose::Sleep);
        p.jump();
        p.tick(300, 0);
        assert_eq!(p.pose(), Pose::Jump);
        assert!(p.lift() > 0);
    }
}
