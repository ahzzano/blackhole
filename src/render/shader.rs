use std::ffi::{CString};

pub struct Shader {
	shader_id: u32,
}

pub type CompiledShader = Option<ShaderProgram>;

impl Shader {
	pub unsafe fn new(src: &str, s_type: u32) -> Option<Self> {
		let mut to_ret = Self{shader_id: 0};
		let mut success = 0;
		unsafe {
			let shader_id = gl::CreateShader(s_type);
			to_ret.shader_id = shader_id;
			gl::ShaderSource(shader_id, 1, &src.as_bytes().as_ptr().cast(), &(src.len().try_into().unwrap()));
			gl::CompileShader(shader_id);

  			gl::GetShaderiv(shader_id, gl::COMPILE_STATUS, &mut success);
  		}

  		if success == 0 {
			println!("WTF");
  			return None
  		}
		return Some(to_ret);
	}
}

impl Drop for Shader {
	fn drop(&mut self) {
		unsafe {
			gl::DeleteShader(self.shader_id);
		}
	}
}

pub struct ShaderProgram {
	vert_shader: u32,
	frag_shader: u32,
	pub prog_id: u32,
}

impl ShaderProgram {
	pub fn new(vert: Shader, frag: Shader) -> Self {
		Self {
			vert_shader: vert.shader_id,
			frag_shader: frag.shader_id,
			prog_id: 0
		}
	}

	pub unsafe fn link(&mut self) {
		unsafe {
			let shader_program = gl::CreateProgram();
			self.prog_id = shader_program;


  			gl::AttachShader(self.prog_id, self.vert_shader);
  			gl::AttachShader(self.prog_id, self.frag_shader);
  			gl::LinkProgram(self.prog_id);
		}
	}

	pub unsafe fn bind(&self) {
		unsafe {
			gl::UseProgram(self.prog_id);
		}
	}

	unsafe fn get_uniform_loc(&self, name: &str) -> i32 {
		unsafe {
			let cname = CString::new(name).unwrap();
			let loc = gl::GetUniformLocation(self.prog_id, cname.as_ptr().cast());
			assert!(loc != -1, "Uniform '{}' location = -1", name);
			return loc;
		}
	}

	pub unsafe fn set_mat4fv(&self, name: &str, mat: ultraviolet::Mat4) {
		unsafe { 
			gl::UniformMatrix4fv(self.get_uniform_loc(name), 1, gl::FALSE, mat.as_array().as_ptr() as *const f32);
		}
	}
}

impl Drop for ShaderProgram {
	fn drop(&mut self) {
		unsafe {
			gl::DeleteProgram(self.prog_id);
		}
	}
}