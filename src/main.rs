extern crate gl;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{LazyLock, Mutex};

use sdl3::video::GLProfile;
use blackhole::BlackHole;
use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use ultraviolet::Mat4;

use crate::ray::Ray;
use crate::render::camera::Camera;

pub mod blackhole;
pub mod consts;
pub mod render;
pub mod ray;

const ASPECT: f32 = 800 as f32/600 as f32; 

static CAMERA: LazyLock<Mutex<Camera>> = LazyLock::new(|| Mutex::new(Camera::default()));
static PROJECTION: LazyLock<Mutex<Mat4>> = LazyLock::new(||
    Mutex::new(
        ultraviolet::projection::perspective_gl(
            45.0_f32.to_radians(),
            ASPECT,
            0.1,
            100.0)
    )
);

fn main() {
    let sdl_context = sdl3::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let gl_attr = video_subsystem.gl_attr();
    gl_attr.set_context_profile(GLProfile::Core);
    gl_attr.set_context_version(4, 0);

    let window = video_subsystem.window("blackhole", 800, 600)
        .opengl()
        // .position_centered()
        .build()
        .unwrap();

    let _ctx = window.gl_create_context().unwrap();
    window.gl_make_current(&_ctx).unwrap();
    gl::load_with(|name| {
        match video_subsystem.gl_get_proc_address(name) {
            Some(p) => p as *const _,
            None => {
                eprintln!("Missing GL symbol: {}", name);
                std::ptr::null()
            }
        }
    });

    let mut event_pump = sdl_context.event_pump().unwrap();

    let bh = Rc::new(RefCell::new(BlackHole::new()));
    // let mut r1 = Ray::new(-0.75, 0.0, 0.0);
    let n_rays = 16;
    let mut rays: Vec<Ray> = Vec::new();
    let mut compiled = false;
    for i in 0..n_rays {
        let r = Ray::new(-5.0,  1.25 - 0.15*(5 as f32), 0.0, bh.clone());

        if !compiled{
            unsafe {
                r.compile_shaders();
            }
            compiled = true;
        }

        rays.push(r);
    }

    let mut next = true;

    unsafe {
        gl::Enable(gl::PROGRAM_POINT_SIZE);
        gl::Viewport(0, 0, 800, 600);
        bh.borrow_mut().compile_shaders();
    }
    
    'run: loop {
        unsafe {
            gl::ClearColor(0.1, 0.1, 0.1, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);

            bh.borrow_mut().draw();
            for r in rays.iter_mut() {
                r.draw();
                r.step();
            }
        }

        window.gl_swap_window();
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit {..} | Event::KeyDown {keycode: Some(Keycode::Escape), ..} => {
                    break 'run
                }
                _ => {}
            }
        }

        // std::thread::sleep(std::time::Duration::new(0, 1_000_000_u32/30));
        std::thread::sleep(std::time::Duration::from_millis(250));

    }
}
