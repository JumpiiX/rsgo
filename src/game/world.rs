use crate::game::{Player, Camera, BulletSystem, AiCharacter};
use cgmath::{InnerSpace, Vector3, Point3};

pub struct World {
    player: Player,
    camera: Camera,
    bullet_system: BulletSystem,
    ai_character: AiCharacter,
    ai_hit_count: u32,
}

impl World {
    #[must_use]
    pub fn new(aspect_ratio: f32) -> Self {
        Self {
            player: Player::new(),
            camera: Camera::new(aspect_ratio),
            bullet_system: BulletSystem::new(),
            ai_character: AiCharacter::new(),
            ai_hit_count: 0,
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
        
        if direction.z < 0.0 {
            let distance = (-room_size - camera_pos.z) / direction.z;
            if distance > 0.0 {
                let point = camera_pos + direction * distance;
                if point.x >= -room_size && point.x <= room_size && 
                   point.y >= -room_height && point.y <= room_height && 
                   distance < closest_distance {
                    closest_distance = distance;
                    hit_point = Some(point);
                    hit_normal = Some(Vector3::new(0.0, 0.0, 1.0));
                }
            }
        }
        
        if direction.z > 0.0 {
            let distance = (room_size - camera_pos.z) / direction.z;
            if distance > 0.0 {
                let point = camera_pos + direction * distance;
                if point.x >= -room_size && point.x <= room_size && 
                   point.y >= -room_height && point.y <= room_height && 
                   distance < closest_distance {
                    closest_distance = distance;
                    hit_point = Some(point);
                    hit_normal = Some(Vector3::new(0.0, 0.0, -1.0));
                }
            }
        }
        
        if direction.x < 0.0 {
            let distance = (-room_size - camera_pos.x) / direction.x;
            if distance > 0.0 {
                let point = camera_pos + direction * distance;
                if point.z >= -room_size && point.z <= room_size && 
                   point.y >= -room_height && point.y <= room_height && 
                   distance < closest_distance {
                    closest_distance = distance;
                    hit_point = Some(point);
                    hit_normal = Some(Vector3::new(1.0, 0.0, 0.0));
                }
            }
        }
        
        if direction.x > 0.0 {
            let distance = (room_size - camera_pos.x) / direction.x;
            if distance > 0.0 {
                let point = camera_pos + direction * distance;
                if point.z >= -room_size && point.z <= room_size && 
                   point.y >= -room_height && point.y <= room_height && 
                   distance < closest_distance {
                    closest_distance = distance;
                    hit_point = Some(point);
                    hit_normal = Some(Vector3::new(-1.0, 0.0, 0.0));
                }
            }
        }
        
        if direction.y < 0.0 {
            let distance = (-room_height - camera_pos.y) / direction.y;
            if distance > 0.0 {
                let point = camera_pos + direction * distance;
                if point.x >= -room_size && point.x <= room_size && 
                   point.z >= -room_size && point.z <= room_size && 
                   distance < closest_distance {
                    closest_distance = distance;
                    hit_point = Some(point);
                    hit_normal = Some(Vector3::new(0.0, 1.0, 0.0));
                }
            }
        }
        
        if direction.y > 0.0 {
            let distance = (room_height - camera_pos.y) / direction.y;
            if distance > 0.0 {
                let point = camera_pos + direction * distance;
                if point.x >= -room_size && point.x <= room_size && 
                   point.z >= -room_size && point.z <= room_size && 
                   distance < closest_distance {
                    closest_distance = distance;
                    hit_point = Some(point);
                    hit_normal = Some(Vector3::new(0.0, -1.0, 0.0));
                }
            }
        }
        
        let ai_pos = self.ai_character.position();
        let ai_size = 0.3;
        let ai_height = 1.8;
        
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
            let ai_hit_point = camera_pos + direction * t_near;
            
            let rel_hit = ai_hit_point - ai_pos;
            
            let tolerance = 0.01;
            let x_plus_dist = (ai_size - rel_hit.x).abs();
            let x_minus_dist = (ai_size + rel_hit.x).abs();
            let z_plus_dist = (ai_size - rel_hit.z).abs();
            let z_minus_dist = (ai_size + rel_hit.z).abs();
            let y_top_dist = (ai_height - rel_hit.y).abs();
            let y_bottom_dist = rel_hit.y.abs();
            
            let min_dist = x_plus_dist.min(x_minus_dist).min(z_plus_dist).min(z_minus_dist).min(y_top_dist).min(y_bottom_dist);
            
            let ai_normal = if (min_dist - x_plus_dist).abs() < tolerance {
                Vector3::new(1.0, 0.0, 0.0)
            } else if (min_dist - x_minus_dist).abs() < tolerance {
                Vector3::new(-1.0, 0.0, 0.0)
            } else if (min_dist - z_plus_dist).abs() < tolerance {
                Vector3::new(0.0, 0.0, 1.0)
            } else if (min_dist - z_minus_dist).abs() < tolerance {
                Vector3::new(0.0, 0.0, -1.0)
            } else if (min_dist - y_top_dist).abs() < tolerance {
                Vector3::new(0.0, 1.0, 0.0)
            } else {
                Vector3::new(0.0, -1.0, 0.0)
            };
            
            let offset_hit_point = ai_hit_point + ai_normal * 0.02;
            self.ai_character.add_bullet_hole(Point3::new(offset_hit_point.x, offset_hit_point.y, offset_hit_point.z), ai_normal);
            self.ai_hit_count += 1;
            log::info!("Hit AI character! Total hits: {}. Normal: ({:.2}, {:.2}, {:.2}), Position: ({:.2}, {:.2}, {:.2})", 
                self.ai_hit_count, ai_normal.x, ai_normal.y, ai_normal.z, offset_hit_point.x, offset_hit_point.y, offset_hit_point.z);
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
    
    #[must_use]
    pub fn ai_hit_count(&self) -> u32 {
        self.ai_hit_count
    }
}