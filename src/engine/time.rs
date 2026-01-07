use std::time::{Duration, Instant};

pub struct TimeManager {
    last_frame: Instant,
    delta_time: Duration,
    fps: f32,
    frame_count: u32,
    fps_timer: Duration,
}

impl TimeManager {
    #[must_use]
    pub fn new() -> Self {
        Self {
            last_frame: Instant::now(),
            delta_time: Duration::ZERO,
            fps: 0.0,
            frame_count: 0,
            fps_timer: Duration::ZERO,
        }
    }

    pub fn update(&mut self) {
        let now = Instant::now();
        self.delta_time = now - self.last_frame;
        self.last_frame = now;

        self.frame_count += 1;
        self.fps_timer += self.delta_time;

        if self.fps_timer >= Duration::from_secs(1) {
            #[allow(clippy::cast_precision_loss)]
            { self.fps = self.frame_count as f32 / self.fps_timer.as_secs_f32(); }
            self.frame_count = 0;
            self.fps_timer = Duration::ZERO;
        }
    }

    #[must_use]
    pub fn delta_time(&self) -> Duration {
        self.delta_time
    }

    #[must_use]
    pub fn delta_time_f32(&self) -> f32 {
        self.delta_time.as_secs_f32()
    }

    #[must_use]
    pub fn fps(&self) -> f32 {
        self.fps
    }
}

impl Default for TimeManager {
    fn default() -> Self {
        Self::new()
    }
}