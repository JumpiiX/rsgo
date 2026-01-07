use cgmath::{Point3, Vector3, InnerSpace};
use crate::game::Camera;

pub struct Player {
    position: Point3<f32>,
    velocity: Vector3<f32>,
    rotation: Vector3<f32>,
    speed: f32,
    sensitivity: f32,
}

impl Player {
    #[must_use]
    pub fn new() -> Self {
        let player = Self {
            position: Point3::new(0.0, -6.0, 2.0),
            velocity: Vector3::new(0.0, 0.0, 0.0),
            rotation: Vector3::new(0.0, 0.0, 0.0),
            speed: 5.0,
            sensitivity: 0.002,
        };
        log::info!("Player created at position: ({:.2}, {:.2}, {:.2})", player.position.x, player.position.y, player.position.z);
        player
    }

    pub fn update(&mut self, delta_time: f32, camera: &mut Camera) {
        let old_position = self.position;
        self.position += self.velocity * delta_time;
        
        if (self.position - old_position).magnitude() > 0.01 {
            log::info!("Player moved to: ({:.2}, {:.2}, {:.2})", self.position.x, self.position.y, self.position.z);
        }
        
        camera.set_position(self.position);
        
        let target = Point3::new(
            self.position.x + self.rotation.y.cos() * self.rotation.x.cos(),
            self.position.y + self.rotation.x.sin(),
            self.position.z + self.rotation.y.sin() * self.rotation.x.cos(),
        );
        camera.set_target(target);
    }

    #[allow(clippy::fn_params_excessive_bools)]
    pub fn process_input(&mut self, forward: bool, backward: bool, left: bool, right: bool) {
        if forward || backward || left || right {
            log::info!("Player input: W={forward} S={backward} A={left} D={right}");
        }
        self.velocity = Vector3::new(0.0, 0.0, 0.0);

        if forward {
            self.velocity += Vector3::new(
                self.rotation.y.cos(),
                0.0,
                self.rotation.y.sin(),
            ) * self.speed;
        }
        if backward {
            self.velocity -= Vector3::new(
                self.rotation.y.cos(),
                0.0,
                self.rotation.y.sin(),
            ) * self.speed;
        }
        if left {
            self.velocity += Vector3::new(
                self.rotation.y.sin(),
                0.0,
                -self.rotation.y.cos(),
            ) * self.speed;
        }
        if right {
            self.velocity -= Vector3::new(
                self.rotation.y.sin(),
                0.0,
                -self.rotation.y.cos(),
            ) * self.speed;
        }
    }

    pub fn process_mouse(&mut self, delta: (f32, f32)) {
        if delta.0.abs() > 0.01 || delta.1.abs() > 0.01 {
            log::info!("Processing mouse delta: ({:.3}, {:.3}) -> rotation: ({:.3}, {:.3})", 
                delta.0, delta.1, self.rotation.x, self.rotation.y);
        }
        self.rotation.y += delta.0 * self.sensitivity;
        self.rotation.x -= delta.1 * self.sensitivity;
        
        self.rotation.x = self.rotation.x.clamp(-1.5, 1.5);
    }

    #[must_use]
    pub fn position(&self) -> Point3<f32> {
        self.position
    }
}

impl Default for Player {
    fn default() -> Self {
        Self::new()
    }
}