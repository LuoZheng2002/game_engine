use cgmath::vec3;
use winit::{
    event::{ElementState, MouseButton},
    keyboard::KeyCode,
};

use crate::milestone1::camera::Camera;

pub struct CameraController {
    pub move_speed: f32,
    pub yaw_speed: f32,
    pub pitch_speed: f32,
    pub move_forward: bool,
    pub move_backward: bool,
    pub move_left: bool,
    pub move_right: bool,
    pub move_up: bool,
    pub move_down: bool,
    pub mouse_right_pressed: bool,
    pub mouse_delta_x: f32,
    pub mouse_delta_y: f32,
    pub delta_seconds: f32,
}

impl CameraController {
    pub fn new(move_speed: f32, yaw_speed: f32, pitch_speed: f32) -> Self {
        Self {
            move_speed,
            yaw_speed,
            pitch_speed,
            move_forward: false,
            move_backward: false,
            move_left: false,
            move_right: false,
            move_up: false,
            move_down: false,
            mouse_right_pressed: false,
            mouse_delta_x: 0.0,
            mouse_delta_y: 0.0,
            delta_seconds: 0.0,
        }
    }

    pub fn handle_key(&mut self, code: KeyCode, is_pressed: bool) {
        if self.mouse_right_pressed {
            match code {
                KeyCode::KeyW | KeyCode::ArrowUp => {
                    self.move_forward = is_pressed;
                }
                KeyCode::KeyA | KeyCode::ArrowLeft => {
                    self.move_left = is_pressed;
                }
                KeyCode::KeyS | KeyCode::ArrowDown => {
                    self.move_backward = is_pressed;
                }
                KeyCode::KeyQ => {
                    self.move_up = is_pressed;
                }
                KeyCode::KeyE => {
                    self.move_down = is_pressed;
                }
                KeyCode::KeyD | KeyCode::ArrowRight => {
                    self.move_right = is_pressed;
                }
                _ => {}
            }
        } else {
            self.move_forward = false;
            self.move_backward = false;
            self.move_left = false;
            self.move_right = false;
            self.move_up = false;
            self.move_down = false;
        }
    }

    pub fn handle_mouse_button(&mut self, state: ElementState, button: MouseButton) {
        match button {
            MouseButton::Right => {
                self.mouse_right_pressed = state.is_pressed();
            }
            _ => {}
        }
    }

    pub fn handle_mouse_move(&mut self, delta_x: f32, delta_y: f32) {
        if self.mouse_right_pressed {
            self.mouse_delta_x += delta_x;
            self.mouse_delta_y += delta_y;
        } else {
            self.mouse_delta_x = 0.0;
            self.mouse_delta_y = 0.0;
        }
    }

    pub fn update_camera(&mut self, camera: &mut Camera) {
        use cgmath::InnerSpace;
        camera.params.yaw += cgmath::Deg(self.yaw_speed * self.mouse_delta_x);
        // positive delta y moves down
        camera.params.pitch += cgmath::Deg(self.pitch_speed * -self.mouse_delta_y);
        self.mouse_delta_x = 0.0;
        self.mouse_delta_y = 0.0;
        let forward = cgmath::Matrix3::from_angle_y(-camera.params.yaw)
            * cgmath::Matrix3::from_angle_x(camera.params.pitch)
            * cgmath::Vector3::new(0.0, 0.0, -1.0);
        let forward_norm = forward.normalize();
        // assume camera has no row
        let right = forward_norm.cross(vec3(0.0, 1.0, 0.0)).normalize();
        let up = forward_norm.cross(right).normalize();

        if self.move_forward {
            println!("Moving forward");
            camera.params.position += forward_norm * self.move_speed * self.delta_seconds;
        }
        if self.move_backward {
            camera.params.position -= forward_norm * self.move_speed * self.delta_seconds;
        }
        if self.move_right {
            camera.params.position += right * self.move_speed * self.delta_seconds;
        }
        if self.move_left {
            camera.params.position -= right * self.move_speed * self.delta_seconds;
        }
        if self.move_up {
            camera.params.position += up * self.move_speed * self.delta_seconds;
        }
        if self.move_down {
            camera.params.position -= up * self.move_speed * self.delta_seconds;
        }

        self.delta_seconds = 0.0;
    }
}
