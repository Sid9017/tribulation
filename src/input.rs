use crate::game::Point;
use raylib_sys::{self as ffi, GamepadAxis as Axis, GamepadButton as Pad, KeyboardKey as Key};

#[derive(Clone, Copy, Default)]
pub struct RawInput {
    pub stick: Point,
    pub directions: [bool; 4],
    pub start: bool,
    pub a: bool,
    pub b: bool,
    pub select: bool,
}

impl RawInput {
    fn movement(self) -> Point {
        let length = self.stick.length();
        const DEAD_ZONE: f32 = 0.21;
        if length > DEAD_ZONE {
            let scale = ((length - DEAD_ZONE) / (1.0 - DEAD_ZONE)).min(1.0) / length;
            return Point::new(self.stick.x * scale, self.stick.z * scale);
        }
        let [left, right, up, down] = self.directions.map(i32::from);
        let dpad = Point::new((right - left) as f32, (down - up) as f32);
        let scale = dpad.length().max(1.0);
        Point::new(dpad.x / scale, dpad.z / scale)
    }
}

#[derive(Default)]
pub struct Input {
    last: RawInput,
    #[cfg(all(target_os = "linux", feature = "gizlet-os"))]
    evdev: crate::evdev::Evdev,
}

pub struct Actions {
    pub movement: Point,
    pub pause: bool,
    pub resume: bool,
    pub stats: bool,
    pub cast: bool,
}

impl Input {
    pub fn poll(&mut self) -> Actions {
        let key = |key: Key| unsafe { ffi::IsKeyDown(key as i32) };
        let mut raw = RawInput {
            directions: [
                key(Key::KEY_A) || key(Key::KEY_LEFT),
                key(Key::KEY_D) || key(Key::KEY_RIGHT),
                key(Key::KEY_W) || key(Key::KEY_UP),
                key(Key::KEY_S) || key(Key::KEY_DOWN),
            ],
            start: key(Key::KEY_ESCAPE),
            a: key(Key::KEY_ENTER) || key(Key::KEY_SPACE),
            b: key(Key::KEY_BACKSPACE),
            select: key(Key::KEY_F3),
            ..RawInput::default()
        };
        #[cfg(all(target_os = "linux", feature = "gizlet-os"))]
        let native = self.evdev.poll(&mut raw, unsafe { ffi::GetTime() });
        #[cfg(not(all(target_os = "linux", feature = "gizlet-os")))]
        let native = false;
        if !native {
            for id in 0..4 {
                if !unsafe { ffi::IsGamepadAvailable(id) } {
                    continue;
                }
                let pressed = |b: Pad| unsafe { ffi::IsGamepadButtonDown(id, b as i32) };
                let axis = |axis: Axis| unsafe { ffi::GetGamepadAxisMovement(id, axis as i32) };
                let stick = Point::new(
                    axis(Axis::GAMEPAD_AXIS_LEFT_X),
                    axis(Axis::GAMEPAD_AXIS_LEFT_Y),
                );
                if stick.length() > raw.stick.length() {
                    raw.stick = stick;
                }
                for (slot, button) in raw.directions.iter_mut().zip([
                    Pad::GAMEPAD_BUTTON_LEFT_FACE_LEFT,
                    Pad::GAMEPAD_BUTTON_LEFT_FACE_RIGHT,
                    Pad::GAMEPAD_BUTTON_LEFT_FACE_UP,
                    Pad::GAMEPAD_BUTTON_LEFT_FACE_DOWN,
                ]) {
                    *slot |= pressed(button);
                }
                raw.start |= pressed(Pad::GAMEPAD_BUTTON_MIDDLE_RIGHT);
                raw.select |= pressed(Pad::GAMEPAD_BUTTON_MIDDLE_LEFT);
                raw.a |= pressed(Pad::GAMEPAD_BUTTON_RIGHT_FACE_RIGHT);
                raw.b |= pressed(Pad::GAMEPAD_BUTTON_RIGHT_FACE_DOWN);
            }
        }
        let actions = Actions {
            movement: raw.movement(),
            pause: raw.start && !self.last.start,
            resume: (raw.a && !self.last.a) || (raw.b && !self.last.b),
            stats: raw.select && !self.last.select,
            cast: raw.a && !self.last.a,
        };
        self.last = raw;
        actions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drift_falls_through_to_normalized_dpad() {
        let input = RawInput {
            stick: Point::new(0.1, -0.1),
            directions: [false, true, true, false],
            ..Default::default()
        };
        let dir = input.movement();
        assert!(dir.x > 0.0 && dir.z < 0.0 && (dir.length() - 1.0).abs() < 0.001);
    }

    #[test]
    fn full_diagonal_stick_is_capped() {
        let input = RawInput {
            stick: Point::new(1.0, 1.0),
            ..Default::default()
        };
        assert!((input.movement().length() - 1.0).abs() < 0.001);
    }
}
