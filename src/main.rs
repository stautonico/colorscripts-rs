use ansi_colours::*;
use clap::Parser;
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageError};
use rand::prelude::IndexedRandom;
use rand::rng;
use std::env;
use std::ffi::OsStr;
use std::path::Path;
use termsize;
use walkdir::WalkDir;

const SUPPORTED_EXTENSIONS: &[&str] = &[
    "png", "apng", "gif", "jpg", "jpeg", "jfif", "pjpeng", "pjp", "png", "tiff", "webp",
];

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
#[group(required=true, args=["art", "art_directory"])]
struct Args {
    #[arg(short, long)]
    art: Option<String>,

    #[arg(long)]
    art_directory: Option<String>,

    #[arg(short, long, default_value_t = false)]
    no_recurse: bool,

    #[arg(short, long, default_value_t = 0)]
    left_padding: u32,

    #[arg(short, long, default_value_t = 0)]
    top_padding: u32,

    #[arg(short, long)]
    resize: bool
}

fn prog() -> Option<String> {
    env::args()
        .next()
        .as_ref()
        .map(Path::new)
        .and_then(Path::file_name)
        .and_then(OsStr::to_str)
        .map(String::from)
}

fn print_error(msg: String) {
    eprintln!(
        "{}: {}",
        prog().unwrap_or("colorscript-rs".parse().unwrap()),
        msg
    );
}

fn list_art_directory(folder: &String, recursive: bool) -> Vec<String> {
    let max_depth = if recursive { usize::MAX } else { 1 };

    let mut art_files: Vec<String> = Vec::new();

    for entry in WalkDir::new(folder)
        .max_depth(max_depth)
        .into_iter()
        .filter_map(Result::ok)
    {
        let path = entry.path();

        // skip directories
        if path.is_dir() {
            continue;
        }

        // get extension as &str (lowercase comparison is usually helpful)
        if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
            if SUPPORTED_EXTENSIONS
                .iter()
                .any(|e| e.eq_ignore_ascii_case(ext))
            {
                art_files.push(path.to_string_lossy().to_string());
            }
        }
    }

    art_files
}

fn resize_to_width(img: &DynamicImage, target_width: u32) -> DynamicImage {
    // Get current dimensions
    let (width, height) = img.dimensions();

    // Compute new height maintaining aspect ratio
    let aspect_ratio = height as f32 / width as f32;
    let target_height = (target_width as f32 * aspect_ratio).round() as u32;

    // Resize using a high-quality filter (Lanczos3)
    img.resize(target_width, target_height, FilterType::Lanczos3)
}

fn main() {
    // We need half the terminal width because each pixel is technically two columns
    let term_width = termsize::get().unwrap().cols / 2;

    let args = Args::parse();

    dbg!(&args);

    let art_files: Vec<String>;

    let art_path: String;

    // Check if we're using a directory (and we're not using a specific art)
    if args.art_directory.is_some() && args.art.is_none() {
        let art_directory = &args.art_directory.unwrap();
        art_files = list_art_directory(&art_directory, !args.no_recurse);

        let mut rng = rng();

        // Pick one at random
        art_path = match art_files.choose(&mut rng) {
            Some(path) => path.to_string(),
            None => {
                print_error(format!(
                    "Provided art directory is empty or contains no supported images: \"{}\"",
                    art_directory
                ));
                std::process::exit(1);
            }
        }
    } else {
        art_path = args.art.unwrap().to_string()
    }

    let raw_img = image::open(&art_path);

    let img = match raw_img {
        Ok(i) => i,
        Err(e) => {
            match e {
                ImageError::Decoding(_) => {
                    print_error(format!("Unable to decode image \"{}\"", &art_path));
                }
                ImageError::Unsupported(_) => {
                    print_error(format!(
                        "The given file format isn't supported \"{}\"",
                        &art_path
                    ));
                }
                _ => {
                    print_error(format!("No such file or directory: \"{}\"", &art_path));
                }
            }
            std::process::exit(1);
        }
    };

    let (width, _) = img.dimensions();

    let img = if width > term_width as u32 && args.resize {
        resize_to_width(&img, term_width as u32)
    } else {
        img
    };

    // Update our image dimensions (we may have resized)
    let (width, height) = img.dimensions();

    dbg!(img.dimensions());



    if &args.top_padding > &0 {
        for _ in 0..args.top_padding {
            println!(" ");
        }
    }

    for y in 0..height {
        if &args.left_padding > &0 {
            print!("{}", " ".repeat(args.left_padding as usize))
        }

        for x in 0..width {
            let pixel = img.get_pixel(x, y);
            let [r, g, b, a] = pixel.0;

            let rgbcolor = rgb::RGB8 { r, g, b };
            let index = ansi256_from_rgb(rgbcolor);
            if a == 0 {
                print!("  ");
            } else {
                print!("\x1b[48;5;{}m \x1b[0m", index);
                print!("\x1b[48;5;{}m \x1b[0m", index,);
            }
        }
        println!();
    }
}
