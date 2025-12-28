use ultraviolet::*;

pub struct Camera {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub fov: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 0.0, 75.0),
            yaw: -90.0,
            pitch: 0.0,
            fov: 60.0
        }
    }
}

impl Camera {
    pub fn view_matrix(&self) -> Mat4{
        // let mut view = Mat4::identity();

        // return view;

        Mat4::look_at(self.position, Vec3::zero(), Vec3::new(0.0, 1.0, 0.0))
    }
}