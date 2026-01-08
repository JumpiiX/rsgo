use crate::engine::Vertex;

#[must_use]
pub fn create_crosshair_vertices() -> (Vec<Vertex>, Vec<u16>) {
    let size = 0.01;
    let thickness = 0.002;
    
    let vertices = vec![
        Vertex { position: [-size, -thickness, 0.0], color: [0.0, 1.0, 0.0] },
        Vertex { position: [size, -thickness, 0.0], color: [0.0, 1.0, 0.0] },
        Vertex { position: [size, thickness, 0.0], color: [0.0, 1.0, 0.0] },
        Vertex { position: [-size, thickness, 0.0], color: [0.0, 1.0, 0.0] },
        
        Vertex { position: [-thickness, -size, 0.0], color: [0.0, 1.0, 0.0] },
        Vertex { position: [thickness, -size, 0.0], color: [0.0, 1.0, 0.0] },
        Vertex { position: [thickness, size, 0.0], color: [0.0, 1.0, 0.0] },
        Vertex { position: [-thickness, size, 0.0], color: [0.0, 1.0, 0.0] },
    ];

    let indices = vec![
        0, 1, 2, 0, 2, 3,
        4, 5, 6, 4, 6, 7,
    ];

    (vertices, indices)
}