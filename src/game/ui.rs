use crate::engine::Vertex;

pub struct UiSystem;

impl UiSystem {
    #[must_use]
    pub fn create_hit_counter_vertices(hit_count: u32) -> (Vec<Vertex>, Vec<u16>) {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        
        let digits = hit_count.to_string();
        let digit_width = 0.03;
        let digit_height = 0.05;
        let start_x = 0.85 - (digits.len() as f32 * digit_width * 1.2);
        let start_y = 0.85;
        
        for (i, digit_char) in digits.chars().enumerate() {
            let x_offset = start_x + (i as f32 * digit_width * 1.2);
            Self::add_digit(&mut vertices, &mut indices, digit_char, x_offset, start_y, digit_width, digit_height);
        }
        
        let label = "HITS: ";
        for (i, char) in label.chars().enumerate() {
            let x_offset = start_x - (label.len() as f32 * digit_width * 1.2) + (i as f32 * digit_width * 1.2);
            Self::add_character(&mut vertices, &mut indices, char, x_offset, start_y, digit_width, digit_height);
        }
        
        (vertices, indices)
    }
    
    fn add_digit(vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>, digit: char, x: f32, y: f32, width: f32, height: f32) {
        let color = [0.0, 1.0, 0.0];
        
        let segments = match digit {
            '0' => vec![true, true, true, false, true, true, true],
            '1' => vec![false, false, true, false, false, true, false],
            '2' => vec![true, false, true, true, true, false, true],
            '3' => vec![true, false, true, true, false, true, true],
            '4' => vec![false, true, true, true, false, true, false],
            '5' => vec![true, true, false, true, false, true, true],
            '6' => vec![true, true, false, true, true, true, true],
            '7' => vec![true, false, true, false, false, true, false],
            '8' => vec![true, true, true, true, true, true, true],
            '9' => vec![true, true, true, true, false, true, true],
            _ => vec![false; 7],
        };
        
        let thickness = 0.002;
        
        if segments[0] {
            Self::add_horizontal_segment(vertices, indices, x, y + height, width, thickness, color);
        }
        if segments[1] {
            Self::add_vertical_segment(vertices, indices, x, y + height/2.0, height/2.0, thickness, color);
        }
        if segments[2] {
            Self::add_vertical_segment(vertices, indices, x + width, y + height/2.0, height/2.0, thickness, color);
        }
        if segments[3] {
            Self::add_horizontal_segment(vertices, indices, x, y + height/2.0, width, thickness, color);
        }
        if segments[4] {
            Self::add_vertical_segment(vertices, indices, x, y, height/2.0, thickness, color);
        }
        if segments[5] {
            Self::add_vertical_segment(vertices, indices, x + width, y, height/2.0, thickness, color);
        }
        if segments[6] {
            Self::add_horizontal_segment(vertices, indices, x, y, width, thickness, color);
        }
    }
    
    fn add_character(vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>, ch: char, x: f32, y: f32, width: f32, height: f32) {
        let color = [0.0, 1.0, 0.0];
        let thickness = 0.002;
        
        match ch {
            'H' => {
                Self::add_vertical_segment(vertices, indices, x, y, height, thickness, color);
                Self::add_vertical_segment(vertices, indices, x + width, y, height, thickness, color);
                Self::add_horizontal_segment(vertices, indices, x, y + height/2.0, width, thickness, color);
            }
            'I' => {
                Self::add_vertical_segment(vertices, indices, x + width/2.0, y, height, thickness, color);
            }
            'T' => {
                Self::add_horizontal_segment(vertices, indices, x, y + height, width, thickness, color);
                Self::add_vertical_segment(vertices, indices, x + width/2.0, y, height, thickness, color);
            }
            'S' => {
                Self::add_horizontal_segment(vertices, indices, x, y + height, width, thickness, color);
                Self::add_vertical_segment(vertices, indices, x, y + height/2.0, height/2.0, thickness, color);
                Self::add_horizontal_segment(vertices, indices, x, y + height/2.0, width, thickness, color);
                Self::add_vertical_segment(vertices, indices, x + width, y, height/2.0, thickness, color);
                Self::add_horizontal_segment(vertices, indices, x, y, width, thickness, color);
            }
            ':' => {
                let dot_size = thickness * 2.0;
                Self::add_horizontal_segment(vertices, indices, x + width/2.0 - dot_size, y + height * 0.7, dot_size * 2.0, dot_size, color);
                Self::add_horizontal_segment(vertices, indices, x + width/2.0 - dot_size, y + height * 0.3, dot_size * 2.0, dot_size, color);
            }
            _ => {}
        }
    }
    
    fn add_horizontal_segment(vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>, x: f32, y: f32, width: f32, thickness: f32, color: [f32; 3]) {
        let base_idx = vertices.len() as u16;
        
        vertices.extend_from_slice(&[
            Vertex { position: [x, y - thickness, 0.0], color },
            Vertex { position: [x + width, y - thickness, 0.0], color },
            Vertex { position: [x + width, y + thickness, 0.0], color },
            Vertex { position: [x, y + thickness, 0.0], color },
        ]);
        
        indices.extend_from_slice(&[
            base_idx, base_idx + 1, base_idx + 2,
            base_idx, base_idx + 2, base_idx + 3,
        ]);
    }
    
    fn add_vertical_segment(vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>, x: f32, y: f32, height: f32, thickness: f32, color: [f32; 3]) {
        let base_idx = vertices.len() as u16;
        
        vertices.extend_from_slice(&[
            Vertex { position: [x - thickness, y, 0.0], color },
            Vertex { position: [x + thickness, y, 0.0], color },
            Vertex { position: [x + thickness, y + height, 0.0], color },
            Vertex { position: [x - thickness, y + height, 0.0], color },
        ]);
        
        indices.extend_from_slice(&[
            base_idx, base_idx + 1, base_idx + 2,
            base_idx, base_idx + 2, base_idx + 3,
        ]);
    }
}