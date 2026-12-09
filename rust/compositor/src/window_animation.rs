use std::time::{Duration, Instant};

/// Short compositor-owned transition shared by native Wayland and XWayland windows.
pub const WINDOW_TRANSITION_DURATION: Duration = Duration::from_millis(220);

#[derive(Debug, Clone, Copy)]
pub struct WindowAnimation {
    started_at: Option<Instant>,
    from_opacity: f32,
    target_opacity: f32,
    opacity: f32,
}

impl WindowAnimation {
    pub fn visible() -> Self {
        Self {
            started_at: None,
            from_opacity: 1.0,
            target_opacity: 1.0,
            opacity: 1.0,
        }
    }

    pub fn entering(now: Instant) -> Self {
        Self {
            started_at: Some(now),
            from_opacity: 0.0,
            target_opacity: 1.0,
            opacity: 0.0,
        }
    }

    pub fn transition_to(&mut self, target_opacity: f32, now: Instant) {
        self.advance(now);
        self.from_opacity = self.opacity;
        self.target_opacity = target_opacity.clamp(0.0, 1.0);
        if (self.from_opacity - self.target_opacity).abs() <= f32::EPSILON {
            self.opacity = self.target_opacity;
            self.started_at = None;
        } else {
            self.started_at = Some(now);
        }
    }

    /// Advance from monotonic time. Returns true while another animation frame is required.
    pub fn advance(&mut self, now: Instant) -> bool {
        let Some(started_at) = self.started_at else {
            return false;
        };
        let elapsed = now.saturating_duration_since(started_at);
        let linear = (elapsed.as_secs_f32() / WINDOW_TRANSITION_DURATION.as_secs_f32())
            .clamp(0.0, 1.0);
        // Smoothstep has zero velocity at both endpoints and avoids a visual pop.
        let eased = linear * linear * (3.0 - 2.0 * linear);
        self.opacity = self.from_opacity + (self.target_opacity - self.from_opacity) * eased;
        if linear >= 1.0 {
            self.opacity = self.target_opacity;
            self.started_at = None;
            false
        } else {
            true
        }
    }

    pub fn opacity(&self) -> f32 {
        self.opacity.clamp(0.0, 1.0)
    }

    pub fn is_active(&self) -> bool {
        self.started_at.is_some()
    }

    pub fn is_exiting(&self) -> bool {
        self.target_opacity <= 0.0 && self.started_at.is_some()
    }

    pub fn is_hidden(&self) -> bool {
        self.target_opacity <= 0.0 && self.started_at.is_none() && self.opacity <= 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::{WindowAnimation, WINDOW_TRANSITION_DURATION};
    use std::time::{Duration, Instant};

    #[test]
    fn entering_uses_smooth_monotonic_opacity() {
        let start = Instant::now();
        let mut animation = WindowAnimation::entering(start);
        assert_eq!(animation.opacity(), 0.0);
        assert!(animation.advance(start + WINDOW_TRANSITION_DURATION / 2));
        let middle = animation.opacity();
        assert!(middle > 0.0 && middle < 1.0);
        assert!(!animation.advance(start + WINDOW_TRANSITION_DURATION));
        assert_eq!(animation.opacity(), 1.0);
        assert!(!animation.is_active());
    }

    #[test]
    fn exiting_reaches_zero_and_can_be_removed() {
        let start = Instant::now();
        let mut animation = WindowAnimation::visible();
        animation.transition_to(0.0, start);
        assert!(animation.is_exiting());
        assert!(!animation.advance(start + WINDOW_TRANSITION_DURATION));
        assert!(animation.is_hidden());
        assert_eq!(animation.opacity(), 0.0);
    }

    #[test]
    fn reversing_a_transition_starts_from_current_opacity() {
        let start = Instant::now();
        let mut animation = WindowAnimation::entering(start);
        animation.advance(start + WINDOW_TRANSITION_DURATION / 2);
        let before = animation.opacity();
        animation.transition_to(0.0, start + WINDOW_TRANSITION_DURATION / 2);
        assert_eq!(animation.opacity(), before);
        assert!(animation.is_exiting());
        animation.advance(start + WINDOW_TRANSITION_DURATION);
        assert!(animation.opacity() < before);
    }

    #[test]
    fn time_before_start_does_not_underflow() {
        let start = Instant::now();
        let mut animation = WindowAnimation::entering(start);
        assert!(animation.advance(start - Duration::from_millis(1)));
        assert_eq!(animation.opacity(), 0.0);
    }
}
