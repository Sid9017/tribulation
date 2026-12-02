use raylib_sys as ffi;
use std::{
    io::Write,
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
};

pub struct Recorder {
    process: Child,
    input: Option<ChildStdin>,
    next: f64,
}

impl Recorder {
    pub fn new(path: &Path) -> Result<Self, String> {
        let (width, height) = unsafe { (ffi::GetRenderWidth(), ffi::GetRenderHeight()) };
        let mut process = Command::new("ffmpeg")
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-y",
                "-f",
                "rawvideo",
                "-pixel_format",
                "rgba",
                "-video_size",
                &format!("{width}x{height}"),
                "-framerate",
                "30",
                "-i",
                "pipe:0",
                "-an",
                "-c:v",
                "libx264",
                "-preset",
                "ultrafast",
                "-crf",
                "20",
                "-pix_fmt",
                "yuv420p",
                "-movflags",
                "+faststart",
            ])
            .arg(path)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .map_err(|e| format!("cannot start the local recording encoder: {e}"))?;
        let input = process.stdin.take();
        Ok(Self {
            process,
            input,
            next: 0.0,
        })
    }

    pub fn capture(&mut self, time: f64) -> Result<(), String> {
        if time < self.next {
            return Ok(());
        }
        self.next += 1.0 / 30.0;
        unsafe {
            ffi::rlDrawRenderBatchActive();
            let mut image = ffi::LoadImageFromScreen();
            if !ffi::IsImageValid(image) {
                return Err("cannot capture the game framebuffer".into());
            }
            ffi::ImageFormat(
                &mut image,
                ffi::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8 as i32,
            );
            let bytes = std::slice::from_raw_parts(
                image.data.cast::<u8>(),
                (image.width * image.height * 4) as usize,
            );
            let result = self
                .input
                .as_mut()
                .ok_or("recording input closed")?
                .write_all(bytes);
            ffi::UnloadImage(image);
            result.map_err(|e| format!("cannot write the recorded frame: {e}"))?;
        }
        Ok(())
    }

    pub fn finish(mut self) -> Result<(), String> {
        drop(self.input.take());
        let status = self.process.wait().map_err(|e| e.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err("recording encoder failed".into())
        }
    }
}
