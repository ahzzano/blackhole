use std::{cell::RefCell, rc::Rc, sync::{LazyLock, Mutex}};

use ultraviolet::*;
use gl::{self, MAX};

use crate::{CAMERA, PROJECTION, blackhole::BlackHole, render::shader::*};

const VERT_SHADER: &str = r#"#version 330 core
  in vec3 pos;
  in float alpha;

  out float o_alpha;

  uniform mat4 uProjection;
  uniform mat4 uView;
  uniform mat4 uModel;

  void main() {
    gl_Position = uProjection * uView * uModel * vec4(pos, 1.0);
    o_alpha = alpha;
    gl_PointSize = 2.0;
  }
"#;

const FRAG_SHADER: &str = r#"#version 330 core
  out vec4 final_color;
  in float o_alpha;

  void main() {
    vec4 bg = vec4(0.19, 0.08, 0.08, 1.0);
    vec4 pt_color = vec4(0.78, 0.412, 0.204, 1.0);
    final_color = mix(pt_color, bg, o_alpha);
  }
"#;

const STEP_SIZE: f32 = 0.00075;
const MAX_TRAIL_SIZE: usize = 25;

type Vertex = [f32; 4];

static RAY_PROGRAM: LazyLock<Mutex<CompiledShader>> = LazyLock::new(||
    Mutex::new(None)
);

pub struct Ray {
    pub position: Vec3,
    pub polar_coords: Vec2,
    pub polar_vel: Vec2,
    pub polar_acc: Vec2,
    blackhole: Rc<RefCell<BlackHole>>,
    prev_points: Vec<Vec3>,
}

static RAY_VBO: Mutex<u32> = Mutex::new(0);
static RAY_VAO: Mutex<u32> = Mutex::new(0);

impl Ray {
    pub fn new(x: f32, y: f32, z: f32, blackhole: Rc<RefCell<BlackHole>>) -> Self {
        let position = Vec3::new(x, y, z);

        let polar_coords = {
            let r = position.x.hypot(position.y);
            // let phi = (position.y /position.x).atan();
            let phi = position.y.atan2(position.x);

            Vec2::new(r, phi)
        };

        let starting_polar_vel = {
            let start = Vec3::new(30.0, 0.0, 0.0);
            let dr = (start.x * x + y * start.y) / polar_coords.x;
            let dphi = (x * start.y - y * start.x) / polar_coords.x.powi(2);

            Vec2::new(dr, dphi)
        };

        let trail = vec![position];

        Self {
            position: position,
            blackhole: blackhole,
            polar_coords: polar_coords,
            polar_vel: starting_polar_vel,
            polar_acc: Vec2::zero(),
            prev_points: trail,
        }
    }

	pub unsafe fn compile_shaders(&self) { 
        if RAY_PROGRAM.lock().unwrap().is_some() {
            return;
        }
		unsafe {
			let v = Shader::new(&VERT_SHADER, gl::VERTEX_SHADER).unwrap();
			let f = Shader::new(&FRAG_SHADER, gl::FRAGMENT_SHADER).unwrap();

			let mut prog = ShaderProgram::new(v, f);
			prog.link();
            let mut pro = RAY_PROGRAM.lock().unwrap();
            *pro = Some(prog);
		}
	}

    pub fn draw(&mut self) {
		unsafe {
            let mut vao = RAY_VAO.lock().unwrap();
            let mut vbo = RAY_VBO.lock().unwrap();

            if *vao == 0 {
                let mut n_vao = 0;
                gl::GenVertexArrays(1, &mut n_vao);
                *vao = n_vao;
            }
			// VAO and VBO initialization
			gl::BindVertexArray(*vao);

            if *vbo == 0 {
                let mut n_vbo = 0;
                gl::GenBuffers(1, &mut n_vbo);
                *vbo = n_vbo

            }
			gl::BindBuffer(gl::ARRAY_BUFFER, *vbo);

		}

        let vert: [Vertex; 1] = [[0.0, 0.0, 0.0, 1.0]];

        // Model Matrix
		let model = Mat4::from_translation(self.position);

		let view = {
			let cam_lock = CAMERA.lock().unwrap();
			cam_lock.view_matrix()
		};

        unsafe {
			gl::VertexAttribPointer(0, 3, gl::FLOAT, gl::FALSE, size_of::<Vertex>().try_into().unwrap(), 0 as *const _);
			gl::EnableVertexAttribArray(0);
			gl::VertexAttribPointer(1, 1, gl::FLOAT, gl::FALSE, size_of::<Vertex>().try_into().unwrap(), 3 as *const _);
			gl::EnableVertexAttribArray(1);

            let prog = RAY_PROGRAM.lock().unwrap();
            let prog = prog.as_ref();
            if let Some(p) = prog {
                p.bind();

				p.set_mat4fv("uProjection", *PROJECTION.lock().unwrap());
				p.set_mat4fv("uView", view);
				p.set_mat4fv("uModel", model);
            }

			gl::BufferData(
				gl::ARRAY_BUFFER,
				(4 * std::mem::size_of::<f32>()) as isize,
				vert.as_ptr().cast(),
				gl::STATIC_DRAW
			);

            gl::DrawArrays(gl::POINTS, 0, 1);
        }
    }

    pub fn geodesic(&self, rs: f32, state: Vec4) -> Vec4 {
        // return f1r, f1phi, f2r, f2phi
        let r = state.x;
        // let phi = state.y;
        let vr = state.z;
        let vphi = state.w;

        let d2r = (r - rs) * vphi.powi(2);
        let d2phi = -2.0/(r as f32) * vr * vphi;

        Vec4::new(vr, vphi, d2r, d2phi)
    }

    pub fn step(&mut self) {
        let bh = self.blackhole.borrow();

        if self.polar_coords.x < bh.radius {
            return
        }

        let rs = bh.radius;
        let h = STEP_SIZE;

        let current_state = Vec4::new(self.polar_coords.x, self.polar_coords.y, self.polar_vel.x, self.polar_vel.y);
        let k1 = h*self.geodesic(rs, current_state);
        let k2 = h*self.geodesic(rs, current_state + k1*0.5);
        let k3 = h*self.geodesic(rs, current_state + k2*0.5);
        let k4 = h*self.geodesic(rs, current_state + k3);

        let new_state = current_state + (k1 + k2 + k3 + k4)/6.0;

        self.polar_coords.x = new_state.x;
        self.polar_coords.y = new_state.y;
        self.polar_vel.x = new_state.z;
        self.polar_vel.y = new_state.w;
        
        let r = self.polar_coords.x;
        let phi = self.polar_coords.y;

        let x = r * phi.cos();
        let y = r * phi.sin();

        self.position = Vec3::new(x, y, 0.0);
        self.prev_points.push(self.position);
    }
}