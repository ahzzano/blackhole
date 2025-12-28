use std::sync::{LazyLock, Mutex};

use ultraviolet::*;
use gl;

use crate::{CAMERA, PROJECTION, render::shader::*};

const N_TRIS: i32 = 16;

const VERT_SHADER: &str = r#"#version 330 core
  layout (location = 0) in vec3 pos;

  uniform mat4 uProjection;
  uniform mat4 uView;
  uniform mat4 uModel;

  void main() {
    gl_Position = uProjection * uView * uModel * vec4(pos, 1.0);
  }
"#;

const FRAG_SHADER: &str = r#"#version 330 core
  out vec4 final_color;

  void main() {
    final_color = vec4(0.3, 0.1, 0.1, 1.0);
  }
"#;

type Vertex = [f32; 3];

static BLACKHOLE_PROGRAM: LazyLock<Mutex<CompiledShader>> = LazyLock::new(|| Mutex::new(None));

static BH_VBO: Mutex<u32> = Mutex::new(0);
static BH_VAO: Mutex<u32> = Mutex::new(0);

pub struct BlackHole {
	position: ultraviolet::Vec3,
	pub radius: f32,
}

impl BlackHole {
	pub fn new() -> Self {
		Self {
			position: Vec3::zero(),
			radius: 5.0,
		}
	}

	pub unsafe fn compile_shaders(&self) { 
		unsafe {
			// Compile the shaders
			let v = Shader::new(&VERT_SHADER, gl::VERTEX_SHADER).unwrap();
			let f = Shader::new(&FRAG_SHADER, gl::FRAGMENT_SHADER).unwrap();

			let mut prog = ShaderProgram::new(v, f);
			prog.link();

			let mut program_lock = BLACKHOLE_PROGRAM.lock().unwrap();
			*program_lock= Some(prog);

			println!("Compiling Shaders");
			// Generate the VBO/VAO
			let mut new_vao = 0;
			let mut new_vbo = 0;

			let mut vbo = BH_VBO.lock().unwrap();
			let mut vao = BH_VAO.lock().unwrap();
			println!("Generating Buffers");

			gl::GenVertexArrays(1, &mut new_vao);
			gl::GenBuffers(1, &mut new_vbo);
			*vao = new_vao;
			*vbo = new_vbo;
			println!("{vbo} {vao}")
		}
	}

	pub unsafe fn draw(&mut self) {
		unsafe {
			// let vao = vao.lo
			let vao = BH_VAO.lock().unwrap();
			let vbo = BH_VBO.lock().unwrap();

			println!("{vao} {vbo}");
			
			// VAO
			gl::BindVertexArray(*vao);
			gl::BindBuffer(gl::ARRAY_BUFFER, *vbo);
		}

		let view = {
			let cam_lock = CAMERA.lock().unwrap();
			cam_lock.view_matrix()
		};

		let model = Mat4::from_translation(self.position);

		let mut vertices: [Vertex; 2 + N_TRIS as usize] = [[0.0,0.0,0.0]; 2 + N_TRIS as usize];
		vertices[0] = [self.position.x, self.position.y, 0.0];

		for i in 0..=N_TRIS {
			let angle = 2.0 * std::f32::consts::PI * (i as f32)/(N_TRIS as f32);

			let x = angle.cos() * self.radius + self.position.x;
			let y = angle.sin() * self.radius + self.position.y;
			// let z = (self.radius*self.radius - x*x - y*y).sqrt();

			vertices[1 + i as usize] = [x, y, 0.0];
		}
		

		unsafe {
			gl::VertexAttribPointer(0, 3, gl::FLOAT, gl::FALSE, size_of::<Vertex>().try_into().unwrap(), 0 as *const _);
			gl::EnableVertexAttribArray(0);

			{
				let prog = BLACKHOLE_PROGRAM.lock().unwrap();
				let prog = prog.as_ref();
				if let Some(p) = prog  {
					p.bind();
					p.set_mat4fv("uProjection", *PROJECTION.lock().unwrap());
					p.set_mat4fv("uView", view);
					p.set_mat4fv("uModel", model);
				}
			}

			gl::BufferData(
				gl::ARRAY_BUFFER,
				(vertices.len() * 3 * std::mem::size_of::<f32>()) as isize,
				vertices.as_ptr().cast(),
				gl::STATIC_DRAW
			);
			
			// println!("Hello world!");
			gl::DrawArrays(gl::TRIANGLE_FAN, 0, N_TRIS + 2);
		}
	}

	pub fn get_position(&self) -> Vec3 {
		self.position
	}
}

impl Drop for BlackHole {
	fn drop(&mut self) {
		let vao = BH_VAO.lock().unwrap();
		let vbo = BH_VBO.lock().unwrap();

		let vao_i = *vao;
		let vbo_i = *vbo;
		unsafe {
			gl::DeleteVertexArrays(1, &vao_i);
			gl::DeleteBuffers(1, &vbo_i);
		}
	}
}