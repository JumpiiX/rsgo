use cgmath::{Matrix4, Point3, Vector3, Deg, perspective, EuclideanSpace};

pub struct Camera {
    position: Point3<f32>,
    target: Point3<f32>,
    up: Vector3<f32>,
    aspect: f32,
    fovy: f32,
    znear: f32,
    zfar: f32,
}

impl Camera {
    #[must_use]
    pub fn new(aspect: f32) -> Self {
        Self {
            position: Point3::new(0.0, 0.0, 0.0),
            target: Point3::new(0.0, 0.0, -1.0),
            up: Vector3::unit_y(),
            aspect,
            fovy: 45.0,
            znear: 0.1,
            zfar: 100.0,
        }
    }

    #[must_use]
    pub fn build_view_projection_matrix(&self) -> Matrix4<f32> {
        use cgmath::{Matrix4, InnerSpace};
        
        let forward = (self.target - self.position).normalize();
        let right = forward.cross(self.up).normalize();
        let up = right.cross(forward).normalize();
        
        let view = Matrix4::new(
            right.x, up.x, -forward.x, 0.0,
            right.y, up.y, -forward.y, 0.0,
            right.z, up.z, -forward.z, 0.0,
            -right.dot(self.position.to_vec()), -up.dot(self.position.to_vec()), forward.dot(self.position.to_vec()), 1.0,
        );
        
        let proj = perspective(Deg(self.fovy), self.aspect, self.znear, self.zfar);
        proj * view
    }

    #[must_use]
    pub fn position(&self) -> Point3<f32> {
        self.position
    }

    pub fn set_position(&mut self, position: Point3<f32>) {
        self.position = position;
    }

    #[must_use]
    pub fn target(&self) -> Point3<f32> {
        self.target
    }

    pub fn set_target(&mut self, target: Point3<f32>) {
        self.target = target;
    }

    pub fn set_aspect(&mut self, aspect: f32) {
        self.aspect = aspect;
    }
}