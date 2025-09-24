use ansi_colours::*;
use clap::Parser;
use image::GenericImageView;
use rgb::RGB;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    list: bool,

    #[arg(short, long)]
    art: String,
}

fn main() {
    let args = Args::parse();

    // dbg!(args);

    // Combine them to create complex results
    let img = image::open(args.art);
    let img = img.unwrap().to_rgba8();
    let (width, height) = img.dimensions();

    for y in 0..height {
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
            // dbg!(index);
        }
        println!();
    }
}
