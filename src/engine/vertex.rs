use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub color: [f32; 3],
}

impl Vertex {
    const ATTRIBS: [wgpu::VertexAttribute; 2] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];

    #[must_use]
    pub fn desc<'a>() -> wgpu::VertexBufferLayout<'a> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBS,
        }
    }
}

#[must_use]
pub fn create_room_vertices() -> (Vec<Vertex>, Vec<u16>) {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    
    let room_size = 20.0;
    let room_height = 8.0;
    
    // Front wall (black) - z = -room_size
    vertices.extend_from_slice(&[
        Vertex { position: [-room_size, -room_height, -room_size], color: [0.0, 0.0, 0.0] },
        Vertex { position: [room_size, -room_height, -room_size], color: [0.0, 0.0, 0.0] },
        Vertex { position: [room_size, room_height, -room_size], color: [0.0, 0.0, 0.0] },
        Vertex { position: [-room_size, room_height, -room_size], color: [0.0, 0.0, 0.0] },
    ]);
    
    // Back wall (dark gray) - z = room_size  
    vertices.extend_from_slice(&[
        Vertex { position: [room_size, -room_height, room_size], color: [0.2, 0.2, 0.2] },
        Vertex { position: [-room_size, -room_height, room_size], color: [0.2, 0.2, 0.2] },
        Vertex { position: [-room_size, room_height, room_size], color: [0.2, 0.2, 0.2] },
        Vertex { position: [room_size, room_height, room_size], color: [0.2, 0.2, 0.2] },
    ]);
    
    // Left wall (dark blue) - x = -room_size
    vertices.extend_from_slice(&[
        Vertex { position: [-room_size, -room_height, room_size], color: [0.0, 0.0, 0.3] },
        Vertex { position: [-room_size, -room_height, -room_size], color: [0.0, 0.0, 0.3] },
        Vertex { position: [-room_size, room_height, -room_size], color: [0.0, 0.0, 0.3] },
        Vertex { position: [-room_size, room_height, room_size], color: [0.0, 0.0, 0.3] },
    ]);
    
    // Right wall (dark red) - x = room_size
    vertices.extend_from_slice(&[
        Vertex { position: [room_size, -room_height, -room_size], color: [0.3, 0.0, 0.0] },
        Vertex { position: [room_size, -room_height, room_size], color: [0.3, 0.0, 0.0] },
        Vertex { position: [room_size, room_height, room_size], color: [0.3, 0.0, 0.0] },
        Vertex { position: [room_size, room_height, -room_size], color: [0.3, 0.0, 0.0] },
    ]);
    
    // Floor (dark green) - y = -room_height
    vertices.extend_from_slice(&[
        Vertex { position: [-room_size, -room_height, -room_size], color: [0.0, 0.3, 0.0] },
        Vertex { position: [-room_size, -room_height, room_size], color: [0.0, 0.3, 0.0] },
        Vertex { position: [room_size, -room_height, room_size], color: [0.0, 0.3, 0.0] },
        Vertex { position: [room_size, -room_height, -room_size], color: [0.0, 0.3, 0.0] },
    ]);
    
    // Ceiling (white) - y = room_height
    vertices.extend_from_slice(&[
        Vertex { position: [-room_size, room_height, room_size], color: [0.8, 0.8, 0.8] },
        Vertex { position: [-room_size, room_height, -room_size], color: [0.8, 0.8, 0.8] },
        Vertex { position: [room_size, room_height, -room_size], color: [0.8, 0.8, 0.8] },
        Vertex { position: [room_size, room_height, room_size], color: [0.8, 0.8, 0.8] },
    ]);
    
    // Create indices for all 6 walls (each wall has 2 triangles)
    for i in 0..6 {
        let base = (i * 4) as u16;
        indices.extend_from_slice(&[
            base, base + 1, base + 2,
            base, base + 2, base + 3,
        ]);
    }
    
    (vertices, indices)
}