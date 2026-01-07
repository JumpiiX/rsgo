use crate::game::{Player, Camera, BulletSystem, AiCharacter};
use cgmath::{InnerSpace, Vector3, Point3};

pub struct World {
    player: Player,
    camera: Camera,
    bullet_system: BulletSystem,
    ai_character: AiCharacter,
}

impl World {
    #[must_use]
    pub fn new(aspect_ratio: f32) -> Self {
        Self {
            player: Player::new(),
            camera: Camera::new(aspect_ratio),
            bullet_system: BulletSystem::new(),
            ai_character: AiCharacter::new(),
        }
    }

    pub fn update(&mut self, delta_time: f32) {
        self.player.update(delta_time, &mut self.camera);
        self.ai_character.update(delta_time);
    }

    pub fn player_mut(&mut self) -> &mut Player {
        &mut self.player
    }

    #[must_use]
    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    pub fn camera_mut(&mut self) -> &mut Camera {
        &mut self.camera
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        #[allow(clippy::cast_precision_loss)]
        let aspect = width as f32 / height as f32;
        self.camera.set_aspect(aspect);
    }

    pub fn shoot(&mut self) {
        let camera_pos = self.camera.position();
        let camera_target = self.camera.target();
        
        let direction = (camera_target - camera_pos).normalize();
        
        let room_size = 20.0;
        let room_height = 8.0;
        let mut closest_distance = f32::INFINITY;
        let mut hit_point = None;
        let mut hit_normal = None;
        
        // Check collision with front wall (z = -room_size)
        if direction.z < 0.0 {
            let distance = (-room_size - camera_pos.z) / direction.z;
            if distance > 0.0 {
                let point = camera_pos + direction * distance;
                if point.x >= -room_size && point.x <= room_size && 
                   point.y >= -room_height && point.y <= room_height && 
                   distance < closest_distance {
                    closest_distance = distance;
                    hit_point = Some(point);
                    hit_normal = Some(Vector3::new(0.0, 0.0, 1.0)); // Normal pointing towards camera
                }
            }
        }
        
        // Check collision with back wall (z = room_size)
        if direction.z > 0.0 {
            let distance = (room_size - camera_pos.z) / direction.z;
            if distance > 0.0 {
                let point = camera_pos + direction * distance;
                if point.x >= -room_size && point.x <= room_size && 
                   point.y >= -room_height && point.y <= room_height && 
                   distance < closest_distance {
                    closest_distance = distance;
                    hit_point = Some(point);
                    hit_normal = Some(Vector3::new(0.0, 0.0, -1.0)); // Normal pointing towards camera
                }
            }
        }
        
        // Check collision with left wall (x = -room_size)
        if direction.x < 0.0 {
            let distance = (-room_size - camera_pos.x) / direction.x;
            if distance > 0.0 {
                let point = camera_pos + direction * distance;
                if point.z >= -room_size && point.z <= room_size && 
                   point.y >= -room_height && point.y <= room_height && 
                   distance < closest_distance {
                    closest_distance = distance;
                    hit_point = Some(point);
                    hit_normal = Some(Vector3::new(1.0, 0.0, 0.0)); // Normal pointing towards camera
                }
            }
        }
        
        // Check collision with right wall (x = room_size)
        if direction.x > 0.0 {
            let distance = (room_size - camera_pos.x) / direction.x;
            if distance > 0.0 {
                let point = camera_pos + direction * distance;
                if point.z >= -room_size && point.z <= room_size && 
                   point.y >= -room_height && point.y <= room_height && 
                   distance < closest_distance {
                    closest_distance = distance;
                    hit_point = Some(point);
                    hit_normal = Some(Vector3::new(-1.0, 0.0, 0.0)); // Normal pointing towards camera
                }
            }
        }
        
        // Check collision with floor (y = -room_height)
        if direction.y < 0.0 {
            let distance = (-room_height - camera_pos.y) / direction.y;
            if distance > 0.0 {
                let point = camera_pos + direction * distance;
                if point.x >= -room_size && point.x <= room_size && 
                   point.z >= -room_size && point.z <= room_size && 
                   distance < closest_distance {
                    closest_distance = distance;
                    hit_point = Some(point);
                    hit_normal = Some(Vector3::new(0.0, 1.0, 0.0)); // Normal pointing up towards camera
                }
            }
        }
        
        // Check collision with ceiling (y = room_height)
        if direction.y > 0.0 {
            let distance = (room_height - camera_pos.y) / direction.y;
            if distance > 0.0 {
                let point = camera_pos + direction * distance;
                if point.x >= -room_size && point.x <= room_size && 
                   point.z >= -room_size && point.z <= room_size && 
                   distance < closest_distance {
                    closest_distance = distance;
                    hit_point = Some(point);
                    hit_normal = Some(Vector3::new(0.0, -1.0, 0.0)); // Normal pointing down towards camera
                }
            }
        }
        
        // Check collision with AI character
        let ai_pos = self.ai_character.position();
        let ai_size = 0.3; // Character collision radius
        let ai_height = 1.8;
        
        // Ray-box intersection for AI character
        let t_min_x = (ai_pos.x - ai_size - camera_pos.x) / direction.x;
        let t_max_x = (ai_pos.x + ai_size - camera_pos.x) / direction.x;
        let t_min_z = (ai_pos.z - ai_size - camera_pos.z) / direction.z;
        let t_max_z = (ai_pos.z + ai_size - camera_pos.z) / direction.z;
        let t_min_y = (ai_pos.y - camera_pos.y) / direction.y;
        let t_max_y = (ai_pos.y + ai_height - camera_pos.y) / direction.y;
        
        let (t_min_x, t_max_x) = if t_min_x > t_max_x { (t_max_x, t_min_x) } else { (t_min_x, t_max_x) };
        let (t_min_z, t_max_z) = if t_min_z > t_max_z { (t_max_z, t_min_z) } else { (t_min_z, t_max_z) };
        let (t_min_y, t_max_y) = if t_min_y > t_max_y { (t_max_y, t_min_y) } else { (t_min_y, t_max_y) };
        
        let t_near = t_min_x.max(t_min_z).max(t_min_y);
        let t_far = t_max_x.min(t_max_z).min(t_max_y);
        
        if t_near <= t_far && t_near > 0.0 && t_near < closest_distance {
            // Hit the AI character
            let ai_hit_point = camera_pos + direction * t_near;
            
            // Calculate proper surface normal based on which face was hit
            let rel_hit = ai_hit_point - ai_pos;
            let ai_normal = if rel_hit.x.abs() > rel_hit.z.abs() && rel_hit.x.abs() > rel_hit.y.abs() {
                Vector3::new(rel_hit.x.signum(), 0.0, 0.0)
            } else if rel_hit.y.abs() > rel_hit.z.abs() {
                Vector3::new(0.0, rel_hit.y.signum(), 0.0)
            } else {
                Vector3::new(0.0, 0.0, rel_hit.z.signum())
            };
            
            // Add bullet hole to the AI character (not the global bullet system)
            let offset_hit_point = ai_hit_point + ai_normal * 0.02;
            self.ai_character.add_bullet_hole(Point3::new(offset_hit_point.x, offset_hit_point.y, offset_hit_point.z), ai_normal);
            log::info!("Hit AI character! Bullet hole at: ({:.2}, {:.2}, {:.2})", offset_hit_point.x, offset_hit_point.y, offset_hit_point.z);
        } else if let (Some(point), Some(normal)) = (hit_point, hit_normal) {
            self.bullet_system.add_bullet_hole(point, normal);
            log::info!("Shot fired! Bullet hole at: ({:.2}, {:.2}, {:.2})", point.x, point.y, point.z);
        } else {
            log::info!("Shot fired but missed all walls and character");
        }
    }

    #[must_use]
    pub fn bullet_system(&self) -> &BulletSystem {
        &self.bullet_system
    }
    
    #[must_use]
    pub fn ai_character_bullet_holes(&self) -> Vec<(Point3<f32>, Vector3<f32>)> {
        self.ai_character.get_bullet_holes_world_positions()
    }
    
    #[must_use]
    pub fn ai_character(&self) -> &AiCharacter {
        &self.ai_character
    }
}