//! R36S event codes and ioctl layout follow Overeaten's Gizlet OS backend.
use crate::{game::Point, input::RawInput};
use std::fs::File;
use std::os::{fd::AsRawFd, unix::fs::OpenOptionsExt};
use std::path::{Path, PathBuf};

const A: usize = 0x131;
const B: usize = 0x130;
const START: usize = 0x13b;
const SELECT: usize = 0x13a;
const DPAD: [usize; 4] = [0x222, 0x223, 0x220, 0x221];
const KEY_BYTES: usize = 0x300 / 8;
const ABS_CODES: [u16; 4] = [0, 1, 0x10, 0x11]; // X, Y, HAT0X, HAT0Y

fn request(number: u64, size: usize) -> libc::c_ulong {
    ((2 << 30) | ((size as u64) << 16) | (u64::from(b'E') << 8) | number) as libc::c_ulong
}

fn bit(bits: &[u8], code: usize) -> bool {
    bits[code / 8] & (1 << (code % 8)) != 0
}

struct Device {
    path: PathBuf,
    file: File,
    keys: [u8; KEY_BYTES],
    axes: [Option<libc::input_absinfo>; 4],
    dropped: bool,
}

impl Device {
    fn open(path: &Path) -> Option<Self> {
        let file = File::options()
            .read(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC)
            .open(path)
            .ok()?;
        let mut caps = [0u8; KEY_BYTES];
        let got = unsafe {
            libc::ioctl(
                file.as_raw_fd(),
                request(0x21, caps.len()),
                caps.as_mut_ptr(),
            )
        };
        if got < 0
            || bit(&caps, 30)
            || !([A, B, START, SELECT]
                .into_iter()
                .chain(DPAD)
                .any(|key| bit(&caps, key)))
        {
            return None;
        }
        let mut device = Self {
            path: path.to_owned(),
            file,
            keys: [0; KEY_BYTES],
            axes: [None; 4],
            dropped: false,
        };
        device.refresh();
        Some(device)
    }

    fn refresh(&mut self) {
        let fd = self.file.as_raw_fd();
        self.keys.fill(0);
        unsafe { libc::ioctl(fd, request(0x18, self.keys.len()), self.keys.as_mut_ptr()) };
        for (slot, code) in self.axes.iter_mut().zip(ABS_CODES) {
            let mut info: libc::input_absinfo = unsafe { std::mem::zeroed() };
            let got = unsafe {
                libc::ioctl(
                    fd,
                    request(0x40 + u64::from(code), std::mem::size_of_val(&info)),
                    &mut info,
                )
            };
            *slot = (got == 0).then_some(info);
        }
    }

    fn read(&mut self) -> bool {
        let mut events: [libc::input_event; 32] = unsafe { std::mem::zeroed() };
        loop {
            let count = unsafe {
                libc::read(
                    self.file.as_raw_fd(),
                    events.as_mut_ptr().cast(),
                    std::mem::size_of_val(&events),
                )
            };
            if count <= 0 {
                return count < 0
                    && std::io::Error::last_os_error().kind() == std::io::ErrorKind::WouldBlock;
            }
            let count = count as usize / std::mem::size_of::<libc::input_event>();
            for event in &events[..count] {
                match (event.type_, event.code) {
                    (0, 3) => self.dropped = true, // SYN_DROPPED: refresh after the next report.
                    (0, 0) if self.dropped => {
                        self.refresh();
                        self.dropped = false;
                    }
                    _ if self.dropped => {}
                    (1, code) if usize::from(code) < KEY_BYTES * 8 && event.value != 2 => {
                        let code = usize::from(code);
                        let mask = 1 << (code % 8);
                        if event.value == 0 {
                            self.keys[code / 8] &= !mask;
                        } else {
                            self.keys[code / 8] |= mask;
                        }
                    }
                    (3, code) => {
                        if let Some(info) = ABS_CODES
                            .iter()
                            .position(|axis| *axis == code)
                            .and_then(|slot| self.axes[slot].as_mut())
                        {
                            info.value = event.value;
                        }
                    }
                    _ => {}
                }
            }
            if count < events.len() {
                return true;
            }
        }
    }

    fn apply(&self, raw: &mut RawInput) {
        let centered = |index: usize| {
            self.axes[index].map_or(0.0, |axis| {
                let half = (axis.maximum as f32 - axis.minimum as f32) * 0.5;
                let offset = axis.value as f32 - axis.minimum as f32 - half;
                if half <= 0.0 || offset.abs() <= axis.flat as f32 {
                    0.0
                } else {
                    (offset / half).clamp(-1.0, 1.0)
                }
            })
        };
        let stick = Point::new(centered(0), centered(1));
        if stick.length() > raw.stick.length() {
            raw.stick = stick;
        }
        let hat_x = self.axes[2].map_or(0, |axis| axis.value);
        let hat_y = self.axes[3].map_or(0, |axis| axis.value);
        for ((slot, code), hat) in
            raw.directions
                .iter_mut()
                .zip(DPAD)
                .zip([hat_x < 0, hat_x > 0, hat_y < 0, hat_y > 0])
        {
            *slot |= hat || bit(&self.keys, code);
        }
        raw.a |= bit(&self.keys, A);
        raw.b |= bit(&self.keys, B);
        raw.start |= bit(&self.keys, START);
        raw.select |= bit(&self.keys, SELECT);
    }
}

#[derive(Default)]
pub struct Evdev {
    devices: Vec<Device>,
    next_scan: f64,
}

impl Evdev {
    pub fn poll(&mut self, raw: &mut RawInput, now: f64) -> bool {
        if now >= self.next_scan {
            self.next_scan = now + 2.0;
            if let Ok(entries) = std::fs::read_dir("/dev/input") {
                for entry in entries
                    .flatten()
                    .filter(|entry| entry.file_name().to_string_lossy().starts_with("event"))
                {
                    let path = entry.path();
                    if !self.devices.iter().any(|device| device.path == path) {
                        if let Some(device) = Device::open(&path) {
                            self.devices.push(device);
                        }
                    }
                }
            }
        }
        self.devices.retain_mut(Device::read);
        for device in &self.devices {
            device.apply(raw);
        }
        !self.devices.is_empty()
    }
}
