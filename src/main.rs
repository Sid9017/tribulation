mod animation;
mod character;
#[cfg(all(target_os = "linux", feature = "gizlet-os"))]
mod evdev;
mod game;
mod input;
mod mesh;
mod recording;
mod scene;

use game::{Player, Point, SPAWN, STEP};
use input::Input;
use mesh::{rgb, WHITE};
use raylib_sys::{self as ffi, Color, Rectangle, RenderTexture2D, Vector2};
use scene::Scene;
use std::ffi::CString;

const DEVICE: bool = cfg!(all(target_os = "linux", feature = "gizlet-os"));
const WIDTH: f32 = 640.0;
const HEIGHT: f32 = 480.0;
const BACKGROUND: Color = rgb(0x11191e);

#[derive(Default)]
struct Options {
    screenshot: Option<CString>,
    seconds: Option<f64>,
    walkthrough: bool,
    lite: bool,
    review_cycle: bool,
    record: Option<std::path::PathBuf>,
}

fn options() -> Result<Option<Options>, String> {
    let mut args = std::env::args().skip(1);
    let mut opts = Options::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--version" => {
                println!("tribulation {}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            "--help" => {
                println!(
                    "tribulation [--lite] [--walkthrough] [--animation-review] [--record FILE.mp4] [--seconds N] [--screenshot FILE.png]"
                );
                return Ok(None);
            }
            "--animation-review" => {
                opts.review_cycle = true;
                opts.walkthrough = true;
            }
            "--record" => {
                let path = std::path::PathBuf::from(args.next().ok_or("--record needs a path")?);
                opts.record = Some(if path.is_absolute() {
                    path
                } else {
                    std::env::current_dir()
                        .map_err(|e| e.to_string())?
                        .join(path)
                });
            }
            "--lite" => opts.lite = true,
            "--walkthrough" => opts.walkthrough = true,
            "--seconds" => {
                opts.seconds = Some(
                    args.next()
                        .and_then(|v| v.parse::<f64>().ok())
                        .filter(|v| v.is_finite() && *v > 0.0)
                        .ok_or_else(|| "--seconds needs a positive duration".to_owned())?,
                );
            }
            "--screenshot" => {
                let input = args.next().ok_or("--screenshot needs a path")?;
                let path = std::path::PathBuf::from(input);
                let path = if path.is_absolute() {
                    path
                } else {
                    std::env::current_dir()
                        .map_err(|e| e.to_string())?
                        .join(path)
                };
                opts.screenshot = Some(
                    CString::new(path.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?,
                );
            }
            _ => return Err(format!("unknown argument {arg}")),
        }
    }
    if opts.review_cycle && opts.seconds.is_none() {
        opts.seconds = Some(12.0);
    }
    Ok(Some(opts))
}

fn main() -> std::process::ExitCode {
    match options().and_then(|opts| opts.map_or(Ok(()), run)) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("tribulation: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run(opts: Options) -> Result<(), String> {
    let lite = DEVICE || opts.lite;
    unsafe {
        ffi::SetTraceLogLevel(ffi::TraceLogLevel::LOG_WARNING as i32);
        if !DEVICE {
            ffi::SetConfigFlags(ffi::ConfigFlags::FLAG_WINDOW_RESIZABLE as u32);
        }
        let (w, h) = if DEVICE {
            (0, 0)
        } else if lite {
            (640, 480)
        } else {
            (1280, 960)
        };
        ffi::InitWindow(w, h, c"Tribulation - Qi Sect / Ashen Shrine".as_ptr());
        if !ffi::IsWindowReady() || ffi::rlGetShaderIdDefault() == 0 {
            return Err("could not open the display".into());
        }
        ffi::SetExitKey(0);
        if !DEVICE {
            ffi::SetWindowMinSize(400, 300);
        }
        // Use a whole number of 60 Hz refresh intervals on the handheld.
        ffi::SetTargetFPS(if lite { 30 } else { 60 });
    }
    let result = play(opts, lite);
    unsafe { ffi::CloseWindow() };
    result
}

fn playback(t: f64) -> Point {
    let direction = (t / 2.0).floor() as u32 % 4;
    [
        Point::new(0.0, -1.0),
        Point::new(1.0, 0.0),
        Point::new(0.0, 1.0),
        Point::new(-1.0, 0.0),
    ][direction as usize]
}

fn review_movement(t: f32) -> Point {
    if t < 4.8 {
        let angle = t / 4.8 * std::f32::consts::TAU;
        Point::new(angle.sin() * 0.72, angle.cos() * 0.72)
    } else if t < 6.6 {
        Point::default()
    } else if t < 8.0 {
        Point::new(0.45, 0.20)
    } else if t < 9.5 {
        Point::new(-0.35, 0.25)
    } else {
        Point::default()
    }
}

fn make_target(width: i32, height: i32) -> Option<RenderTexture2D> {
    use ffi::{rlFramebufferAttachTextureType as Texture, rlFramebufferAttachType as Attachment};
    unsafe {
        let id = ffi::rlLoadFramebuffer();
        if id == 0 {
            return None;
        }
        // Initialize the color attachment from pixel data. This also works on
        // GLES drivers where raylib's null-data render-texture allocation fails.
        let image = ffi::GenImageColor(width, height, BACKGROUND);
        let texture = ffi::LoadTextureFromImage(image);
        ffi::UnloadImage(image);
        ffi::rlFramebufferAttach(
            id,
            texture.id,
            Attachment::RL_ATTACHMENT_COLOR_CHANNEL0 as i32,
            Texture::RL_ATTACHMENT_TEXTURE2D as i32,
            0,
        );
        let depth = ffi::Texture2D {
            id: ffi::rlLoadTextureDepth(width, height, true),
            width,
            height,
            mipmaps: 1,
            // Raylib stores depth as a Texture2D and checks that this metadata is positive.
            format: 19,
        };
        ffi::rlFramebufferAttach(
            id,
            depth.id,
            Attachment::RL_ATTACHMENT_DEPTH as i32,
            Texture::RL_ATTACHMENT_RENDERBUFFER as i32,
            0,
        );
        let target = RenderTexture2D { id, texture, depth };
        if ffi::IsRenderTextureValid(target) && ffi::rlFramebufferComplete(id) {
            ffi::SetTextureFilter(texture, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
            ffi::SetTextureWrap(texture, ffi::TextureWrap::TEXTURE_WRAP_CLAMP as i32);
            Some(target)
        } else {
            ffi::UnloadRenderTexture(target);
            None
        }
    }
}

fn play(opts: Options, lite: bool) -> Result<(), String> {
    let (width, height) = if lite { (480, 360) } else { (1280, 960) };
    let target = make_target(width, height);
    if target.is_none() {
        eprintln!("tribulation: offscreen target unavailable, drawing at screen resolution");
    }
    let result = play_loop(opts, target);
    if let Some(target) = target {
        unsafe { ffi::UnloadRenderTexture(target) };
    }
    result
}

fn play_loop(opts: Options, target: Option<RenderTexture2D>) -> Result<(), String> {
    let mut scene = Scene::new();
    let mut recorder = opts
        .record
        .as_ref()
        .map(|p| recording::Recorder::new(p))
        .transpose()?;
    let screen_effect = scene::ScreenEffect::new();
    let mut player = Player::default();
    let mut previous = SPAWN;
    let mut input = Input::default();
    let mut elapsed = 0.0;
    let mut accumulator = 0.0;
    let mut paused = false;
    let mut stats = false;
    let mut frame_times = Vec::new();
    let mut saved = None;
    let mut steps = 0u32;
    let start = unsafe { ffi::GetTime() };
    while !unsafe { ffi::WindowShouldClose() } {
        let now = unsafe { ffi::GetTime() } - start;
        let dt = unsafe { ffi::GetFrameTime() };
        if opts.seconds.is_some() && dt > 0.0 && now > 0.25 {
            frame_times.push(dt * 1000.0);
        }
        let dt = dt.min(0.10);
        let actions = input.poll();
        if actions.pause {
            paused = !paused;
        } else if paused && actions.resume {
            paused = false;
        }
        if !DEVICE
            && !opts.walkthrough
            && opts.seconds.is_none()
            && opts.screenshot.is_none()
            && !unsafe { ffi::IsWindowFocused() }
        {
            paused = true;
        }
        stats ^= actions.stats;
        if !paused {
            if actions.cast
                || (opts.walkthrough && !opts.review_cycle && steps % 210 == 0)
                || (opts.review_cycle && (steps == 330 || steps == 480))
            {
                player.channel_qi();
            }
            accumulator += dt;
            let movement = if opts.walkthrough {
                if opts.review_cycle {
                    review_movement(elapsed)
                } else {
                    playback(f64::from(elapsed))
                }
            } else if opts.screenshot.is_some() {
                Point::default()
            } else {
                actions.movement
            };
            while accumulator >= STEP {
                previous = player.pos;
                player.step(movement);
                elapsed += STEP;
                accumulator -= STEP;
                steps += 1;
            }
        }
        let pos = previous.mix(player.pos, accumulator / STEP);
        scene.follow(pos, dt);
        let stop = opts.seconds.is_some_and(|duration| now >= duration);
        let capture = opts
            .screenshot
            .as_ref()
            .filter(|_| stop || (opts.seconds.is_none() && now >= 0.25));
        unsafe {
            if let Some(target) = target {
                ffi::BeginTextureMode(target);
                ffi::ClearBackground(BACKGROUND);
                scene.draw(&player, pos, elapsed);
                ffi::EndTextureMode();
            }
            ffi::BeginDrawing();
            ffi::ClearBackground(rgb(0x0d0e10));
            let screen_w = ffi::GetScreenWidth() as f32;
            let screen_h = ffi::GetScreenHeight() as f32;
            let scale = (screen_w / WIDTH).min(screen_h / HEIGHT);
            let view = Rectangle {
                x: (screen_w - WIDTH * scale) * 0.5,
                y: (screen_h - HEIGHT * scale) * 0.5,
                width: WIDTH * scale,
                height: HEIGHT * scale,
            };
            let (render_width, render_height) = if let Some(target) = target {
                let source = Rectangle {
                    x: 0.0,
                    y: 0.0,
                    width: target.texture.width as f32,
                    height: -target.texture.height as f32,
                };
                screen_effect.begin(elapsed);
                ffi::DrawTexturePro(
                    target.texture,
                    source,
                    view,
                    Vector2 { x: 0.0, y: 0.0 },
                    0.0,
                    WHITE,
                );
                screen_effect.end();
                (target.texture.width, target.texture.height)
            } else {
                ffi::ClearBackground(BACKGROUND);
                scene.draw(&player, pos, elapsed);
                (ffi::GetRenderWidth(), ffi::GetRenderHeight())
            };
            let camera = ffi::Camera2D {
                offset: Vector2 {
                    x: view.x,
                    y: view.y,
                },
                target: Vector2 { x: 0.0, y: 0.0 },
                rotation: 0.0,
                zoom: scale,
            };
            ffi::BeginMode2D(camera);
            draw_overlay(
                paused,
                stats.then(|| scene.counts()),
                render_width,
                render_height,
            );
            ffi::EndMode2D();
            if let Some(path) = capture {
                ffi::rlDrawRenderBatchActive();
                let image = ffi::LoadImageFromScreen();
                saved = Some(ffi::ExportImage(image, path.as_ptr()));
                ffi::UnloadImage(image);
            }
            if let Some(recorder) = &mut recorder {
                recorder.capture(now)?;
            }
            ffi::EndDrawing();
        }
        if stop || capture.is_some() {
            break;
        }
    }
    if !frame_times.is_empty() {
        frame_times.sort_unstable_by(f32::total_cmp);
        let percentile = |fraction: f32| {
            frame_times[((frame_times.len() - 1) as f32 * fraction).ceil() as usize]
        };
        let (draws, triangles) = scene.counts();
        let (width, height) = target.map_or_else(
            || unsafe { (ffi::GetRenderWidth(), ffi::GetRenderHeight()) },
            |buffer| (buffer.texture.width, buffer.texture.height),
        );
        println!("{} frames, p50 {:.1} ms, p95 {:.1} ms, p99 {:.1} ms; {}x{} scene; {} 3D draws, {} triangles; {} ticks; player {:.2},{:.2}",
            frame_times.len(), percentile(0.50), percentile(0.95), percentile(0.99), width, height, draws, triangles,
            steps, player.pos.x, player.pos.z);
    }
    if let Some(recorder) = recorder {
        recorder.finish()?;
    }
    if opts.screenshot.is_some() && saved != Some(true) {
        return Err("could not export the screenshot".into());
    }
    Ok(())
}

fn draw_overlay(paused: bool, stats: Option<(u32, u32)>, width: i32, height: i32) {
    unsafe {
        ffi::DrawRectangleGradientV(
            0,
            0,
            640,
            57,
            ffi::Fade(rgb(0x070c0d), 0.7),
            ffi::Fade(rgb(0x070c0d), 0.0),
        );
        ffi::DrawText(c"ASHEN SHRINE".as_ptr(), 24, 17, 13, rgb(0xb7aa87));
        ffi::DrawText(c"QI SECT".as_ptr(), 24, 34, 9, rgb(0x8d9f95));
        ffi::DrawLine(24, 51, 117, 51, ffi::Fade(rgb(0x887951), 0.45));
        if !DEVICE && !paused {
            ffi::DrawRectangleGradientV(
                0,
                440,
                640,
                40,
                ffi::Fade(rgb(0x070c0d), 0.0),
                ffi::Fade(rgb(0x070c0d), 0.65),
            );
            ffi::DrawText(
                c"WASD / STICK  MOVE    SPACE / A  QI STRIKE    SCROLL  ZOOM".as_ptr(),
                24,
                457,
                10,
                rgb(0xa7aaa0),
            );
        }
        if paused {
            ffi::DrawRectangle(0, 0, 640, 480, ffi::Fade(rgb(0x141417), 0.62));
            ffi::DrawRectangle(195, 190, 250, 93, rgb(0x202127));
            ffi::DrawRectangleLines(195, 190, 250, 93, rgb(0x75624e));
            ffi::DrawText(c"PAUSED".as_ptr(), 275, 208, 24, rgb(0xe0d2b9));
            let keys = if DEVICE {
                c"START  /  A  /  B"
            } else {
                c"ESC  /  ENTER"
            };
            let text_width = ffi::MeasureText(keys.as_ptr(), 15);
            ffi::DrawText(
                keys.as_ptr(),
                (640 - text_width) / 2,
                246,
                15,
                rgb(0xc4b8a6),
            );
        }
        if let Some((draws, triangles)) = stats {
            if let Ok(text) = CString::new(format!(
                "{} FPS   {}x{}   {} draws   {} tris",
                ffi::GetFPS(),
                width,
                height,
                draws,
                triangles
            )) {
                ffi::DrawRectangle(8, 8, 360, 24, ffi::Fade(rgb(0x141417), 0.85));
                ffi::DrawText(text.as_ptr(), 15, 13, 14, rgb(0xe0d2b9));
            }
        }
    }
}
