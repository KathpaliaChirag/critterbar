// CLAUDE 28-12-26 :: the front door. Reads the command and hands over.
//   critterbar                    bar beside whatever you already have
//   critterbar --replace          also hide the Windows taskbar (comes back on exit)
//   critterbar --restore          bring the Windows taskbar back, whatever happened
//   critterbar --quit             close a running bar
//   critterbar wallpaper [theme] [--set] | wallpaper --undo
//   critterbar preview            write PNG pictures into docs/
// Release builds have no console window; CLI commands still report errors by exit code.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use critterbar::art::Theme;
use critterbar::canvas::{over, Canvas};
use critterbar::layout::{self, Frame, Status};
use critterbar::pet::Pet;
use critterbar::scene;
use std::path::Path;

#[cfg(windows)]
mod win;

// CLAUDE 28-12-26 :: PNG wants plain RGBA while we store premultiplied ARGB.
// Everything saved here sits on an opaque backdrop, so alpha is always 255.
fn save_png(path: &Path, cv: &Canvas) -> Result<(), Box<dyn std::error::Error>> {
    let mut data = Vec::with_capacity(cv.px.len() * 4);
    for p in &cv.px {
        let p = over(*p, 0xFF2B2B3A);
        data.extend([(p >> 16) as u8, (p >> 8) as u8, p as u8, 255]);
    }
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), cv.w as u32, cv.h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&data)?;
    Ok(())
}

fn preview() -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all("docs")?;
    for theme in [Theme::Blockland, Theme::Sakura] {
        let status = Status { time: "21:07".into(), date: "MON 28".into(), cpu: 12, ram: 61, battery: Some(84) };
        let pet = Pet::new(190, 7);
        let bar = layout::draw(&Frame {
            width: 480, theme, pet: &pet, windows: 5, active: Some(1),
            hover: Some(layout::Target::Pet), status: &status, tick: 40,
        });
        save_png(Path::new(&format!("docs/bar-{}.png", theme.key())), &bar.scaled(3))?;
        let wall = scene::wallpaper(theme, 1280, 720).scaled(scene::ZOOM);
        save_png(Path::new(&format!("docs/wallpaper-{}.png", theme.key())), &wall)?;
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |f: &str| args.iter().any(|a| a == f);
    let result: Result<(), Box<dyn std::error::Error>> = if has("preview") {
        preview()
    } else {
        #[cfg(windows)]
        {
            win::command(&args, has("--replace"))
        }
        #[cfg(not(windows))]
        {
            let _ = has;
            Err("CritterBar runs on Windows; only `preview` works elsewhere".into())
        }
    };
    if let Err(e) = result {
        eprintln!("critterbar: {e}");
        std::process::exit(1);
    }
}
