mod video;

use std::{collections::HashSet, f32::consts::PI};

use glam::vec3;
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

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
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
                    video.camera.yaw += xrel / height * PI / 2.0;
                    video.camera.pitch -= yrel / height * PI / 2.0;
                }
                _ => {}
            }
        }

        let mut velocity = 0.0;
        let mut speed = 0.1;
        if held_keys.contains(&Keycode::LShift) {
            speed *= 2.0;
        }

        if held_keys.contains(&Keycode::W) {
            velocity += speed;
        }
        if held_keys.contains(&Keycode::S) {
            velocity -= speed;
        }

        video.camera.transform.position += video.camera.forward() * velocity;

        let mut velocity = 0.0;

        if held_keys.contains(&Keycode::D) {
            velocity += speed;
        }
        if held_keys.contains(&Keycode::A) {
            velocity -= speed;
        }

        video.camera.transform.position += video.camera.right() * velocity;

        if held_keys.contains(&Keycode::Space) {
            video.camera.transform.position.z += speed;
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
