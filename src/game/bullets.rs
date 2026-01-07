use cgmath::{Point3, Vector3};
use crate::engine::Vertex;

pub struct BulletHole {
    pub position: Point3<f32>,
    pub surface_normal: Vector3<f32>,
    pub created_time: std::time::Instant,
}

pub struct BulletSystem {
    pub holes: Vec<BulletHole>,
}

impl BulletSystem {
    #[must_use]
    pub fn new() -> Self {
        Self {
            holes: Vec::new(),
        }
    }

    pub fn add_bullet_hole(&mut self, position: Point3<f32>, surface_normal: Vector3<f32>) {
        self.holes.push(BulletHole {
            position,
            surface_normal,
            created_time: std::time::Instant::now(),
        });
    }

    #[must_use]
    pub fn create_bullet_vertices(&self) -> (Vec<Vertex>, Vec<u16>) {
        self.create_bullet_vertices_with_additional(&[])
    }

    #[must_use]
    pub fn create_bullet_vertices_with_additional(&self, additional_holes: &[(Point3<f32>, Vector3<f32>)]) -> (Vec<Vertex>, Vec<u16>) {
        use cgmath::{Vector3, InnerSpace};
        
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let hole_radius = 0.08;
        let segments = 12;

        // Process wall bullet holes
        for (_hole_index, hole) in self.holes.iter().enumerate() {
            self.add_single_bullet_hole(&mut vertices, &mut indices, hole.position, hole.surface_normal, hole_radius, segments);
        }

        // Process additional bullet holes (from AI character)
        for &(position, normal) in additional_holes {
            self.add_single_bullet_hole(&mut vertices, &mut indices, position, normal, hole_radius, segments);
        }

        (vertices, indices)
    }

    fn add_single_bullet_hole(&self, vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>, position: Point3<f32>, surface_normal: Vector3<f32>, hole_radius: f32, segments: usize) {
        use cgmath::{Vector3, InnerSpace};
        
        #[allow(clippy::cast_possible_truncation)]
        let base_index = (vertices.len()) as u16;
        
        // Create a coordinate system aligned with the surface
        let normal = surface_normal.normalize();
        
        // Find two perpendicular vectors to the normal (tangent and bitangent)
        let up = if normal.y.abs() > 0.9 {
            Vector3::new(1.0, 0.0, 0.0)
        } else {
            Vector3::new(0.0, 1.0, 0.0)
        };
        
        let tangent = normal.cross(up).normalize();
        let bitangent = normal.cross(tangent).normalize();
        
        // Offset the hole slightly away from the surface to avoid z-fighting
        let offset_position = position + normal * 0.001;
        
        // Center vertex
        vertices.push(Vertex {
            position: [offset_position.x, offset_position.y, offset_position.z],
            color: [1.0, 0.0, 0.0]
        });
        
        // Create circle vertices oriented to the surface
        for i in 0..segments {
            let angle = 2.0 * std::f32::consts::PI * i as f32 / segments as f32;
            let circle_pos = offset_position + 
                tangent * (hole_radius * angle.cos()) + 
                bitangent * (hole_radius * angle.sin());
            
            vertices.push(Vertex {
                position: [circle_pos.x, circle_pos.y, circle_pos.z],
                color: [1.0, 0.0, 0.0]
            });
        }
        
        // Create triangle indices
        for i in 0..segments {
            let next_i = (i + 1) % segments;
            indices.extend_from_slice(&[
                base_index,
                base_index + 1 + i as u16,
                base_index + 1 + next_i as u16,
            ]);
        }
    }
}

impl Default for BulletSystem {
    fn default() -> Self {
        Self::new()
    }
}