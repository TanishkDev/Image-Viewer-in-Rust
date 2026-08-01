use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use std::time::Duration;
use std::{println, thread};
mod parser;
fn main() {
    let sdl_context = sdl3::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();
    let image: parser::PpmImage = parser::load_image("test.ppm");
    let window = video_subsystem
        .window("Image Viewer", image.width, image.height)
        .resizable()
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas();
    for y in 0..image.height {
        for x in 0..image.width {
            let idx = ((y * image.width + x) * 3) as usize;
            let r = image.pixels[idx];
            let g = image.pixels[idx + 1];
            let b = image.pixels[idx + 2];
            canvas.set_draw_color(sdl3::pixels::Color::RGB(r, g, b));
            canvas.draw_point(sdl3::rect::Point::new(x as i32, y as i32));
        }
    }
    let mut event_pump = sdl_context.event_pump().unwrap();
    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => break 'running,
                Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                _ => {}
            }
        }
        canvas.present();
        thread::sleep(Duration::from_millis(30000));
    }
}
