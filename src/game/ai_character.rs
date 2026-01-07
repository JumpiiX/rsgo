use cgmath::{Point3, Vector3, InnerSpace};
use crate::engine::Vertex;
use rand::Rng;

pub struct BulletHole {
    pub relative_position: Vector3<f32>,
    pub normal: Vector3<f32>,
}

pub struct AiCharacter {
    position: Point3<f32>,
    velocity: Vector3<f32>,
    target_position: Point3<f32>,
    speed: f32,
    direction_change_timer: f32,
    direction_change_interval: f32,
    animation_time: f32,
    facing_direction: f32,
    bullet_holes: Vec<BulletHole>,
}

impl AiCharacter {
    #[must_use]
    pub fn new() -> Self {
        let mut rng = rand::thread_rng();
        let start_x = rng.gen_range(-15.0..15.0);
        let start_z = rng.gen_range(-15.0..15.0);
        let start_pos = Point3::new(start_x, -7.0, start_z);
        
        Self {
            position: start_pos,
            velocity: Vector3::new(0.0, 0.0, 0.0),
            target_position: start_pos,
            speed: 2.0,
            direction_change_timer: 0.0,
            direction_change_interval: 2.0,
            animation_time: 0.0,
            facing_direction: 0.0,
            bullet_holes: Vec::new(),
        }
    }
    
    pub fn update(&mut self, delta_time: f32) {
        self.direction_change_timer += delta_time;
        self.animation_time += delta_time;
        
        // Change direction randomly every few seconds
        if self.direction_change_timer >= self.direction_change_interval {
            self.pick_new_random_target();
            self.direction_change_timer = 0.0;
            
            // Randomize next interval
            let mut rng = rand::thread_rng();
            self.direction_change_interval = rng.gen_range(1.0..4.0);
        }
        
        // Move towards target
        let direction = self.target_position - self.position;
        let distance = direction.magnitude();
        
        if distance > 0.1 {
            self.velocity = direction.normalize() * self.speed;
            // Update facing direction
            self.facing_direction = direction.z.atan2(direction.x);
        } else {
            // Reached target, pick a new one
            self.pick_new_random_target();
        }
        
        // Update position
        let new_position = self.position + self.velocity * delta_time;
        
        // Keep within room bounds (with some margin)
        let room_size = 19.0;
        let room_height = 7.5;
        
        if new_position.x >= -room_size && new_position.x <= room_size &&
           new_position.z >= -room_size && new_position.z <= room_size &&
           new_position.y >= -room_height && new_position.y <= room_height {
            self.position = new_position;
        } else {
            // Hit a wall, pick new target away from walls
            self.pick_new_random_target();
        }
    }
    
    fn pick_new_random_target(&mut self) {
        let mut rng = rand::thread_rng();
        self.target_position = Point3::new(
            rng.gen_range(-15.0..15.0),
            -7.0, // Stay on the floor
            rng.gen_range(-15.0..15.0),
        );
    }
    
    #[must_use]
    pub fn position(&self) -> Point3<f32> {
        self.position
    }
    
    pub fn add_bullet_hole(&mut self, world_hit_point: Point3<f32>, normal: Vector3<f32>) {
        let relative_position = Vector3::new(
            world_hit_point.x - self.position.x,
            world_hit_point.y - self.position.y,
            world_hit_point.z - self.position.z,
        );
        self.bullet_holes.push(BulletHole {
            relative_position,
            normal,
        });
    }
    
    #[must_use]
    pub fn get_bullet_holes_world_positions(&self) -> Vec<(Point3<f32>, Vector3<f32>)> {
        self.bullet_holes.iter().map(|hole| {
            let world_pos = Point3::new(
                self.position.x + hole.relative_position.x,
                self.position.y + hole.relative_position.y,
                self.position.z + hole.relative_position.z,
            );
            (world_pos, hole.normal)
        }).collect()
    }
    
    #[must_use]
    pub fn create_character_vertices(&self) -> (Vec<Vertex>, Vec<u16>) {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        
        let pos = self.position;
        let height = 1.8;
        
        // Walking animation
        let walk_cycle = self.animation_time * 4.0; // Speed of walk cycle
        let leg_swing = (walk_cycle.sin() * 0.3).clamp(-0.3, 0.3);
        let arm_swing = (walk_cycle.sin() * 0.2).clamp(-0.2, 0.2);
        
        // Character facing direction
        let cos_facing = self.facing_direction.cos();
        let sin_facing = self.facing_direction.sin();
        
        // HEAD (sphere-like)
        let head_y = pos.y + height + 0.15;
        let head_size = 0.12;
        self.add_head(&mut vertices, &mut indices, pos.x, head_y, pos.z, head_size);
        
        // BODY (rectangular torso)
        let body_width = 0.25;
        let body_depth = 0.15;
        let body_height = 0.6;
        let body_bottom = pos.y + height * 0.3;
        let body_top = body_bottom + body_height;
        self.add_body(&mut vertices, &mut indices, pos.x, body_bottom, pos.z, body_width, body_depth, body_height);
        
        // ARMS with swing animation
        let shoulder_y = body_top - 0.1;
        let arm_length = 0.4;
        let left_arm_x = pos.x - (body_width * 0.5);
        let right_arm_x = pos.x + (body_width * 0.5);
        
        // Left arm
        let left_arm_end_x = left_arm_x + arm_swing * cos_facing;
        let left_arm_end_z = pos.z + arm_swing * sin_facing;
        self.add_limb(&mut vertices, &mut indices, left_arm_x, shoulder_y, pos.z, left_arm_end_x, shoulder_y - 0.3, left_arm_end_z, [1.0, 0.8, 0.6]);
        
        // Right arm (opposite swing)
        let right_arm_end_x = right_arm_x - arm_swing * cos_facing;
        let right_arm_end_z = pos.z - arm_swing * sin_facing;
        self.add_limb(&mut vertices, &mut indices, right_arm_x, shoulder_y, pos.z, right_arm_end_x, shoulder_y - 0.3, right_arm_end_z, [1.0, 0.8, 0.6]);
        
        // LEGS with walking animation
        let hip_y = body_bottom;
        let leg_length = height * 0.5;
        let left_leg_x = pos.x - 0.1;
        let right_leg_x = pos.x + 0.1;
        
        // Left leg
        let left_foot_x = left_leg_x + leg_swing * cos_facing;
        let left_foot_z = pos.z + leg_swing * sin_facing;
        self.add_limb(&mut vertices, &mut indices, left_leg_x, hip_y, pos.z, left_foot_x, pos.y, left_foot_z, [0.0, 0.0, 0.8]);
        
        // Right leg (opposite swing)
        let right_foot_x = right_leg_x - leg_swing * cos_facing;
        let right_foot_z = pos.z - leg_swing * sin_facing;
        self.add_limb(&mut vertices, &mut indices, right_leg_x, hip_y, pos.z, right_foot_x, pos.y, right_foot_z, [0.0, 0.0, 0.8]);
        
        (vertices, indices)
    }
    
    fn add_head(&self, vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>, x: f32, y: f32, z: f32, size: f32) {
        let base_idx = vertices.len() as u16;
        
        // Create a simple cubic head
        let head_color = [1.0, 0.8, 0.6]; // Skin color
        vertices.extend_from_slice(&[
            Vertex { position: [x - size, y - size, z - size], color: head_color },
            Vertex { position: [x + size, y - size, z - size], color: head_color },
            Vertex { position: [x + size, y + size, z - size], color: head_color },
            Vertex { position: [x - size, y + size, z - size], color: head_color },
            Vertex { position: [x - size, y - size, z + size], color: head_color },
            Vertex { position: [x + size, y - size, z + size], color: head_color },
            Vertex { position: [x + size, y + size, z + size], color: head_color },
            Vertex { position: [x - size, y + size, z + size], color: head_color },
        ]);
        
        // Head faces
        let cube_indices = [
            0, 1, 2, 0, 2, 3, // Front
            5, 4, 7, 5, 7, 6, // Back
            4, 0, 3, 4, 3, 7, // Left
            1, 5, 6, 1, 6, 2, // Right
            3, 2, 6, 3, 6, 7, // Top
            4, 5, 1, 4, 1, 0, // Bottom
        ];
        
        for &idx in &cube_indices {
            indices.push(base_idx + idx);
        }
    }
    
    fn add_body(&self, vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>, x: f32, y: f32, z: f32, width: f32, depth: f32, height: f32) {
        let base_idx = vertices.len() as u16;
        let body_color = [0.8, 0.2, 0.2]; // Red shirt
        
        let half_width = width * 0.5;
        let half_depth = depth * 0.5;
        
        vertices.extend_from_slice(&[
            Vertex { position: [x - half_width, y, z - half_depth], color: body_color },
            Vertex { position: [x + half_width, y, z - half_depth], color: body_color },
            Vertex { position: [x + half_width, y + height, z - half_depth], color: body_color },
            Vertex { position: [x - half_width, y + height, z - half_depth], color: body_color },
            Vertex { position: [x - half_width, y, z + half_depth], color: body_color },
            Vertex { position: [x + half_width, y, z + half_depth], color: body_color },
            Vertex { position: [x + half_width, y + height, z + half_depth], color: body_color },
            Vertex { position: [x - half_width, y + height, z + half_depth], color: body_color },
        ]);
        
        let cube_indices = [
            0, 1, 2, 0, 2, 3, // Front
            5, 4, 7, 5, 7, 6, // Back
            4, 0, 3, 4, 3, 7, // Left
            1, 5, 6, 1, 6, 2, // Right
            3, 2, 6, 3, 6, 7, // Top
            4, 5, 1, 4, 1, 0, // Bottom
        ];
        
        for &idx in &cube_indices {
            indices.push(base_idx + idx);
        }
    }
    
    fn add_limb(&self, vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>, x1: f32, y1: f32, z1: f32, x2: f32, y2: f32, z2: f32, color: [f32; 3]) {
        let base_idx = vertices.len() as u16;
        let thickness = 0.04;
        
        // Create a simple cylindrical limb using rectangles
        vertices.extend_from_slice(&[
            Vertex { position: [x1 - thickness, y1, z1], color },
            Vertex { position: [x1 + thickness, y1, z1], color },
            Vertex { position: [x2 + thickness, y2, z2], color },
            Vertex { position: [x2 - thickness, y2, z2], color },
            Vertex { position: [x1, y1 - thickness, z1], color },
            Vertex { position: [x1, y1 + thickness, z1], color },
            Vertex { position: [x2, y2 + thickness, z2], color },
            Vertex { position: [x2, y2 - thickness, z2], color },
        ]);
        
        // Limb faces
        indices.extend_from_slice(&[
            base_idx, base_idx + 1, base_idx + 2,
            base_idx, base_idx + 2, base_idx + 3,
            base_idx + 4, base_idx + 5, base_idx + 6,
            base_idx + 4, base_idx + 6, base_idx + 7,
        ]);
    }
}

impl Default for AiCharacter {
    fn default() -> Self {
        Self::new()
    }
}