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
    gl_PointSize = 5.0;
  }
"#;

const FRAG_SHADER: &str = r#"#version 330 core
  out vec4 final_color;

  void main() {
    final_color = vec4(1.0, 1.0, 1.0, 1.0);
  }
"#;

type Vertex = [f32; 3];

static RAY_PROGRAM: LazyLock<Mutex<CompiledShader>> = LazyLock::new(||
    Mutex::new(None)
);

pub struct Ray {
    pub position: Vec3,
    blackhole: Rc<RefCell<BlackHole>>
}

impl Ray {
    pub fn new(x: f32, y: f32, z: f32, blackhole: Rc<RefCell<BlackHole>>) -> Self {
        Self {
            position: Vec3::new(x, y, z),
            blackhole: blackhole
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
		let mut vao = 0;
		let mut vbo = 0;

		unsafe {
			// VAO and VBO initialization
			gl::GenVertexArrays(1, &mut vao);
			gl::BindVertexArray(vao);

			gl::GenBuffers(1, &mut vbo);
			gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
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
        self.position = self.position + Vec3::new(0.015, 0.0, 0.0);
    }
}