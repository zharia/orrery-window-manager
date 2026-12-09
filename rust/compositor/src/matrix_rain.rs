//! Native, local-only AstraSwitch matrix-rain simulation.
//!
//! This is the visual algorithm extracted from AstraSwitchTradeMatrix.js.
//! Trade/SSE, RPC, browser canvas and custom-element lifecycle are intentionally
//! absent. The renderer consumes one pair of glyph samples per column.

use std::time::{Duration, Instant};

/// Uniform data passed to the compositor-owned matrix transition shader.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MatrixTransitionSample {
    pub elapsed_seconds: f32,
    pub progress: f32,
    pub cover: bool,
    pub seed: f32,
}

pub const CELL_SIZE: f32 = 16.0;
pub const MIN_SPEED: f32 = 0.5;
pub const MAX_SPEED: f32 = 1.5;
pub const DRIFT_SPEED: f32 = 0.15;
pub const GRADIENT_SPEED: f32 = 0.0005;
pub const RESET_PROBABILITY: f32 = 0.025;
pub const TRAIL_DECAY_ALPHA: f32 = 0.1;
pub const TRANSITION_DURATION: Duration = Duration::from_millis(1_600);

const CHARACTERS: &str = "アァカサタナハマヤャラワガザダバパイィキシチニヒミリヰギジヂビピウゥクスツヌフムユュルグズブヅプエェケセテネヘメレヱゲゼデベペオォコソトノホモヨョロヲゴゾドボポヴッン0123456789";

const GRADIENT: [(f32, [u8; 3]); 4] = [
    (0.0, [0, 82, 155]),
    (0.25, [0, 119, 192]),
    (0.65, [40, 185, 245]),
    (1.0, [106, 223, 255]),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DriftState {
    Left,
    Stationary,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RainGlyph {
    pub character: char,
    pub x: f32,
    pub y: f32,
    /// RGB, in the 0..=255 range.
    pub color: [u8; 3],
    pub leader: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RainFrame {
    pub width: u32,
    pub height: u32,
    pub glyphs: Vec<RainGlyph>,
    pub trail_decay_alpha: f32,
}

#[derive(Debug, Clone)]
struct Column {
    y: f32,
    speed: f32,
    x: f32,
    drift: DriftState,
    drift_velocity: f32,
}

#[derive(Debug, Clone)]
pub struct MatrixRain {
    columns: Vec<Column>,
    width: u32,
    height: u32,
    gradient_position: f32,
    gradient_direction: f32,
    rng: u64,
    started_at: Instant,
    direction: TransitionDirection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionDirection {
    Reveal,
    Cover,
}

impl MatrixRain {
    pub fn new(width: u32, height: u32, direction: TransitionDirection, seed: u64) -> Self {
        let mut rain = Self {
            columns: Vec::new(),
            width,
            height,
            gradient_position: 0.0,
            gradient_direction: 1.0,
            rng: seed.max(1),
            started_at: Instant::now(),
            direction,
        };
        rain.resize(width, height);
        rain
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(1);
        self.height = height.max(1);
        let count = (self.width as f32 / CELL_SIZE).floor() as usize;
        let previous_count = self.columns.len();
        self.columns.resize_with(count, || Column {
            y: 1.0,
            speed: MIN_SPEED,
            x: 0.0,
            drift: DriftState::Stationary,
            drift_velocity: 0.0,
        });
        let new_speeds: Vec<f32> = (previous_count..count)
            .map(|_| self.random_range(MIN_SPEED, MAX_SPEED))
            .collect();
        for (index, column) in self.columns.iter_mut().enumerate() {
            column.x = index as f32 * CELL_SIZE;
            if index >= previous_count {
                column.speed = new_speeds[index - previous_count];
            }
        }
    }

    pub fn progress(&self, now: Instant) -> f32 {
        (now.saturating_duration_since(self.started_at).as_secs_f32()
            / TRANSITION_DURATION.as_secs_f32())
        .clamp(0.0, 1.0)
    }

    pub fn complete(&self, now: Instant) -> bool {
        self.progress(now) >= 1.0
    }

    pub fn frame(&mut self) -> RainFrame {
        self.gradient_position += GRADIENT_SPEED * self.gradient_direction;
        if self.gradient_position > 1.0 || self.gradient_position < 0.0 {
            self.gradient_direction *= -1.0;
            self.gradient_position = self.gradient_position.clamp(0.0, 1.0);
        }
        let tail_color = gradient_color(self.gradient_position);
        let lead_color = [106, 223, 255];
        let mut glyphs = Vec::with_capacity(self.columns.len() * 2);

        for index in 0..self.columns.len() {
            self.update_drift(index);
            let x = {
                let column = &mut self.columns[index];
                column.x += column.drift_velocity;
                column.x
            };
            let y = self.columns[index].y;
            let tail = random_character(&mut self.rng);
            let leader = random_character(&mut self.rng);
            glyphs.push(RainGlyph {
                character: tail,
                x,
                y: (y - 1.0) * CELL_SIZE,
                color: tail_color,
                leader: false,
            });
            glyphs.push(RainGlyph {
                character: leader,
                x,
                y: y * CELL_SIZE,
                color: lead_color,
                leader: true,
            });

            if y * CELL_SIZE > self.height as f32
                && next_random(&mut self.rng) > 1.0 - RESET_PROBABILITY
            {
                let speed = MIN_SPEED + next_random(&mut self.rng) * (MAX_SPEED - MIN_SPEED);
                let column = &mut self.columns[index];
                column.y = 0.0;
                column.speed = speed;
                column.x = index as f32 * CELL_SIZE;
                column.drift = DriftState::Stationary;
                column.drift_velocity = 0.0;
            }
            self.columns[index].y += self.columns[index].speed;
        }

        RainFrame {
            width: self.width,
            height: self.height,
            glyphs,
            trail_decay_alpha: TRAIL_DECAY_ALPHA,
        }
    }

    fn update_drift(&mut self, index: usize) {
        let current = self.columns[index].drift;
        let sample = self.random_f32();
        let next = match current {
            DriftState::Left if sample < 0.995 => DriftState::Left,
            DriftState::Left if sample < 0.999 => DriftState::Stationary,
            DriftState::Left => DriftState::Right,
            DriftState::Stationary if sample < 0.1 => DriftState::Left,
            DriftState::Stationary if sample < 0.9 => DriftState::Stationary,
            DriftState::Stationary => DriftState::Right,
            DriftState::Right if sample < 0.001 => DriftState::Left,
            DriftState::Right if sample < 0.005 => DriftState::Stationary,
            DriftState::Right => DriftState::Right,
        };
        let column = &mut self.columns[index];
        column.drift = next;
        column.drift_velocity = match next {
            DriftState::Left => -DRIFT_SPEED,
            DriftState::Stationary => 0.0,
            DriftState::Right => DRIFT_SPEED,
        };
    }

    fn random_f32(&mut self) -> f32 {
        next_random(&mut self.rng)
    }

    fn random_range(&mut self, min: f32, max: f32) -> f32 {
        min + self.random_f32() * (max - min)
    }
}

fn next_random(rng: &mut u64) -> f32 {
    // xorshift64*: deterministic per transition, no global/random dependency.
    let mut x = *rng;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *rng = x;
    let value = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
    (value >> 40) as f32 / ((1u32 << 24) as f32)
}

fn random_character(rng: &mut u64) -> char {
    let mut x = *rng;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *rng = x;
    let value = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
    let index = (value as usize) % CHARACTERS.chars().count();
    CHARACTERS.chars().nth(index).unwrap_or('ア')
}

fn gradient_color(position: f32) -> [u8; 3] {
    for pair in GRADIENT.windows(2) {
        let (start, left) = pair[0];
        let (end, right) = pair[1];
        if position <= end {
            let amount = ((position - start) / (end - start)).clamp(0.0, 1.0);
            return std::array::from_fn(|channel| {
                (left[channel] as f32 + (right[channel] as f32 - left[channel] as f32) * amount)
                    .round() as u8
            });
        }
    }
    GRADIENT[3].1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resize_uses_sixteen_pixel_columns() {
        let rain = MatrixRain::new(1920, 1080, TransitionDirection::Reveal, 7);
        assert_eq!(rain.columns.len(), 120);
    }

    #[test]
    fn frame_emits_tail_and_highlighted_leader_for_each_column() {
        let mut rain = MatrixRain::new(320, 200, TransitionDirection::Reveal, 7);
        let frame = rain.frame();
        assert_eq!(frame.glyphs.len(), 40);
        assert_eq!(frame.glyphs.iter().filter(|glyph| glyph.leader).count(), 20);
        assert!(frame
            .glyphs
            .iter()
            .all(|glyph| glyph.character.is_ascii_digit()
                || ('ァ'..='ン').contains(&glyph.character)));
    }

    #[test]
    fn gradient_endpoints_match_astraswitch_palette() {
        assert_eq!(gradient_color(0.0), [0, 82, 155]);
        assert_eq!(gradient_color(0.25), [0, 119, 192]);
        assert_eq!(gradient_color(0.65), [40, 185, 245]);
        assert_eq!(gradient_color(1.0), [106, 223, 255]);
    }

    #[test]
    fn reveal_and_cover_share_monotonic_transition_progress() {
        let reveal = MatrixRain::new(64, 64, TransitionDirection::Reveal, 1);
        let cover = MatrixRain::new(64, 64, TransitionDirection::Cover, 1);
        let now = Instant::now() + Duration::from_millis(800);
        assert!((reveal.progress(now) - 0.5).abs() < 0.01);
        assert!((reveal.progress(now) - cover.progress(now)).abs() < 0.001);
    }

    #[test]
    fn resize_reconciles_column_count_and_keeps_width_nonzero() {
        let mut rain = MatrixRain::new(640, 480, TransitionDirection::Cover, 2);
        rain.resize(1280, 720);
        assert_eq!(rain.columns.len(), 80);
        rain.resize(0, 0);
        assert_eq!(rain.width, 1);
        assert_eq!(rain.height, 1);
        assert_eq!(rain.columns.len(), 0);
    }
}
