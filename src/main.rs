// CLAUDE 28-12-26 :: the front door. Reads the command and hands over.
//   critterbar                    bar beside whatever you already have
//   critterbar --replace          also hide the Windows taskbar (comes back on exit)
//   critterbar --restore          bring the Windows taskbar back, whatever happened
//   critterbar --quit             close a running bar
//   critterbar wallpaper [theme] [--set] | wallpaper --undo
//   critterbar preview            write PNG pictures into docs/
// Release builds have no console window; CLI commands still report errors by exit code.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use critterbar::art::{self, Theme};
use critterbar::canvas::{over, rgb, Canvas};
use critterbar::font;
use critterbar::layout::{self, Frame, Status};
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

// CLAUDE 28-12-26 :: one sheet with every wallpaper and one with every bar, so
// all designs can be compared at a glance.
fn paste(sheet: &mut Canvas, part: &Canvas, x0: i32, y0: i32) {
    for y in 0..part.h {
        for x in 0..part.w {
            sheet.put(x0 + x, y0 + y, part.get(x, y));
        }
    }
}

fn preview() -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all("docs")?;
    let count = Theme::all().count() as i32;
    let mut walls = Canvas::new(1280, (count + 3) / 4 * 180);
    let mut bars = Canvas::new(960, count * layout::TOTAL * 2);
    for theme in Theme::all() {
        let i = theme.0 as i32;
        // Painted at 320x180 art pixels, the same picture a 1280x720 screen gets.
        let mut wall = scene::wallpaper(theme, 1280, 720);
        let label = format!("{} - {}", theme.design().name, theme.design().hero);
        wall.rect(3, 3, font::width(&label) + 6, 11, rgb(0x101018));
        font::text(&mut wall, 6, 6, &label, rgb(0xffffff));
        paste(&mut walls, &wall, i % 4 * 320, i / 4 * 180);
        let status = Status { time: "21:07".into(), date: "MON 28".into(), cpu: 12, ram: 61, battery: Some(84) };
        let mut bar = layout::draw(&Frame {
            width: 480, theme, windows: 5, active: Some(1), hover: None, status: &status, tick: 40, confirm_quit: false,
        });
        art::hero(&mut bar, theme, art::Pose::Stand, 190, layout::SKY - art::SPRITE_H, false);
        paste(&mut bars, &bar.scaled(2), 0, i * layout::TOTAL * 2);
    }
    save_png(Path::new("docs/wallpapers.png"), &walls)?;
    save_png(Path::new("docs/bars.png"), &bars)?;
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
