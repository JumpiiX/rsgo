use winit::keyboard::{KeyCode, PhysicalKey};
use std::collections::HashSet;

pub struct InputManager {
    keys_pressed: HashSet<KeyCode>,
    mouse_delta: (f32, f32),
    mouse_position: (f32, f32),
}

impl InputManager {
    #[must_use]
    pub fn new() -> Self {
        Self {
            keys_pressed: HashSet::new(),
            mouse_delta: (0.0, 0.0),
            mouse_position: (0.0, 0.0),
        }
    }

    pub fn key_pressed(&mut self, key: PhysicalKey) {
        if let PhysicalKey::Code(code) = key {
            self.keys_pressed.insert(code);
        }
    }

    pub fn key_released(&mut self, key: PhysicalKey) {
        if let PhysicalKey::Code(code) = key {
            self.keys_pressed.remove(&code);
        }
    }

    #[must_use]
    pub fn is_key_pressed(&self, key: KeyCode) -> bool {
        self.keys_pressed.contains(&key)
    }

    pub fn update_mouse_delta(&mut self, delta: (f32, f32)) {
        self.mouse_delta = delta;
    }

    pub fn update_mouse_position(&mut self, position: (f32, f32)) {
        self.mouse_position = position;
    }

    #[must_use]
    pub fn mouse_delta(&self) -> (f32, f32) {
        self.mouse_delta
    }

    #[must_use]
    pub fn mouse_position(&self) -> (f32, f32) {
        self.mouse_position
    }

    pub fn reset_mouse_delta(&mut self) {
        self.mouse_delta = (0.0, 0.0);
    }
}

impl Default for InputManager {
    fn default() -> Self {
        Self::new()
    }
}