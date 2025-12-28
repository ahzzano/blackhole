use std::{cell::RefCell, rc::Rc, sync::{LazyLock, Mutex}};

use ultraviolet::*;
use gl;

use crate::{CAMERA, PROJECTION, blackhole::BlackHole, render::shader::*};

const VERT_SHADER: &str = r#"#version 330 core
  layout (location = 0) in vec3 pos;

  uniform mat4 uProjection;
  uniform mat4 uView;
  uniform mat4 uModel;

  void main() {
    gl_Position = uProjection * uView * uModel * vec4(pos, 1.0);
    gl_PointSize = 2.0;
  }
"#;

const FRAG_SHADER: &str = r#"#version 330 core
  out vec4 final_color;

  void main() {
    final_color = vec4(1.0, 1.0, 1.0, 1.0);
  }
"#;

const STEP_SIZE: f32 = 0.001;
type Vertex = [f32; 3];

static RAY_PROGRAM: LazyLock<Mutex<CompiledShader>> = LazyLock::new(||
    Mutex::new(None)
);

pub struct Ray {
    pub position: Vec3,
    pub polar_coords: Vec2,
    pub polar_vel: Vec2,
    pub polar_acc: Vec2,
    blackhole: Rc<RefCell<BlackHole>>,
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
            let start = Vec3::new(125.0, 0.0, 0.0);
            let dr = (start.x * x + y * start.y) / polar_coords.x;
            let dphi = (x * start.y - y * start.x) / polar_coords.x.powi(2);

            Vec2::new(dr, dphi)
        };

        Self {
            position: position,
            blackhole: blackhole,
            polar_coords: polar_coords,
            polar_vel: starting_polar_vel,
            polar_acc: Vec2::zero(),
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
		let mut vbo = 0;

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

        let vert: [Vertex; 1] = [[0.0, 0.0, 0.0]];

        // Model Matrix
		let model = Mat4::from_translation(self.position);

		let view = {
			let cam_lock = CAMERA.lock().unwrap();
			cam_lock.view_matrix()
		};

        unsafe {
			gl::VertexAttribPointer(0, 3, gl::FLOAT, gl::FALSE, size_of::<Vertex>().try_into().unwrap(), 0 as *const _);
			gl::EnableVertexAttribArray(0);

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
				(3 * std::mem::size_of::<f32>()) as isize,
				vert.as_ptr().cast(),
				gl::STATIC_DRAW
			);

            gl::DrawArrays(gl::POINTS, 0, 1);
        }
    }

    pub fn step(&mut self) {
        let bh = self.blackhole.borrow();
        println!("BEFORE: {:#?}", self.position);

        if self.polar_coords.x < bh.radius {
            return
        }

        let rs = bh.radius;
         
        let r = self.polar_coords.x;
        println!("{0:?}", self.polar_coords);

        // self.polar_acc.x = -(rs/2.0*r.powi(2) * (1.0-rs/r).powi(3)) * self.polar_vel.y.powi(2);
        self.polar_acc.x = (r - rs) * self.polar_vel.y.powi(2);
        self.polar_acc.y = -2.0/(r as f32) * self.polar_vel.x * self.polar_vel.y;

        self.polar_vel += self.polar_acc * STEP_SIZE;
        self.polar_coords += self.polar_vel * STEP_SIZE;

        let r = self.polar_coords.x;
        let phi = self.polar_coords.y;
        println!("{r} {phi} {0}", phi.cos());

        let x = r * phi.cos();
        let y = r * phi.sin();

        self.position = Vec3::new(x, y, 0.0);
        // self.position = Vec3::new(x, y, 0.0);
        println!("AFTER: {:#?}", self.position);
    }
}