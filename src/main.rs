mod video;

use std::{collections::HashSet, f32::consts::PI};

use glam::{Vec3, vec3};
use sdl3::{event::Event, keyboard::Keycode};

use crate::video::{MiscData, Transform, Video};

fn main() {
    let sdl = sdl3::init().unwrap();
    let mut video = Video::new(sdl.video().unwrap()).unwrap();
    let mut event_pump = sdl.event_pump().unwrap();
    let mouse = sdl.mouse();
    mouse.set_relative_mouse_mode(video.get_window(), true);

    let mut moving_square = MiscData {
        transform: Transform {
            position: vec3(-9.0, 3.0, -10.0),
            scale: vec3(1.0, 1.0, 1.0),
        },
    };

    let mut held_keys: HashSet<Keycode> = HashSet::new();

    let mut last_frame_time = sdl3::timer::ticks();

    'running: loop {
        let now = sdl3::timer::ticks();
        let delta_time = now - last_frame_time;
        last_frame_time = now;
        let delta_time = delta_time as f32 / 1000.0;

        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => break 'running,
                Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => mouse.set_relative_mouse_mode(
                    video.get_window(),
                    !mouse.relative_mouse_mode(video.get_window()),
                ),
                Event::KeyDown {
                    keycode: Some(keycode),
                    repeat: false,
                    ..
                } => {
                    held_keys.insert(keycode);
                }
                Event::KeyUp {
                    keycode: Some(keycode),
                    ..
                } => {
                    held_keys.remove(&keycode);
                }
                Event::MouseMotion { xrel, yrel, .. } => {
                    let height = video.get_window().size_in_pixels().1 as f32;
                    video.camera.yaw += xrel / height * video.camera.fov.to_radians();
                    video.camera.pitch -= yrel / height * video.camera.fov.to_radians();
                }
                _ => {}
            }
        }

        let mut velocity = Vec3::ZERO;
        let mut speed = 10.0;
        if held_keys.contains(&Keycode::LShift) {
            speed *= 2.0;
        }

        if held_keys.contains(&Keycode::W) {
            velocity += speed * video.camera.forward();
        }
        if held_keys.contains(&Keycode::S) {
            velocity -= speed * video.camera.forward();
        }

        if held_keys.contains(&Keycode::D) {
            velocity += speed * video.camera.right();
        }
        if held_keys.contains(&Keycode::A) {
            velocity -= speed * video.camera.right();
        }

        if held_keys.contains(&Keycode::Space) {
            velocity.z += speed;
        }

        if held_keys.contains(&Keycode::LCtrl) {
            velocity.z -= speed;
        }

        video.camera.transform.position += velocity * delta_time;

        if held_keys.contains(&Keycode::Up) {
            video.camera.fov -= 90.0 * delta_time;
        }
        if held_keys.contains(&Keycode::Down) {
            video.camera.fov += 90.0 * delta_time;
        }

        if moving_square.transform.position.x > 7.5 {
            moving_square.transform.position.x -= 16.0;
        } else if moving_square.transform.position.x < -8.5 {
            moving_square.transform.position.x += 16.0;
        }

        video.draw(MiscData {
            transform: Transform {
                position: vec3(3.0, 0.0, -10.0),
                scale: vec3(1.0, 1.0, 1.0),
            },
        });
        video.draw(MiscData {
            transform: Transform {
                position: vec3(-3.0, 0.0, -10.0),
                scale: vec3(1.0, 1.0, 1.0),
            },
        });
        video.draw(MiscData {
            transform: Transform {
                position: vec3(0.0, 0.0, 5.0),
                scale: vec3(1.0, 1.0, 1.0),
            },
        });
        video.draw(MiscData {
            transform: Transform {
                position: vec3(10.0, 10.0, 0.0),
                scale: vec3(1.0, 1.0, 1.0),
            },
        });
        video.draw(MiscData {
            transform: Transform {
                position: vec3(-10.0, 0.0, 0.0),
                scale: vec3(1.0, 1.0, 1.0),
            },
        });
        video.draw(MiscData {
            transform: Transform {
                position: vec3(0.0, 10.0, 0.0),
                scale: vec3(1.0, 1.0, 1.0),
            },
        });
        video.draw(MiscData {
            transform: Transform {
                position: vec3(0.0, -10.0, 0.0),
                scale: vec3(1.0, 1.0, 1.0),
            },
        });

        video.draw(moving_square);

        moving_square.transform.position.x += 0.1;
        if moving_square.transform.position.x < -7.5 {
            let mut moving_square_shadow = moving_square;
            moving_square_shadow.transform.position.x += 16.0;
            video.draw(moving_square_shadow);
        }

        video.camera.pitch = video.camera.pitch.clamp(-PI / 2.0, PI / 2.0);
        video.render().unwrap();
    }
}
