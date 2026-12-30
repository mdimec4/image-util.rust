use image::ImageReader;
use image_util::{grayscale_c, grayscale_rust};
use std::{
    error::Error,
    hint::black_box,
    io::{Error as IoError, ErrorKind},
    time::Instant,
};

const ITERATIONS: usize = 100;

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::env::args_os().nth(1).ok_or_else(|| {
        IoError::new(ErrorKind::InvalidInput, "usage: compare <image-path>")
    })?;
    let image = ImageReader::open(input)?.decode()?;

    let start = Instant::now();
    for _ in 0..ITERATIONS {
        black_box(grayscale_c(&image)?);
    }
    let c_elapsed = start.elapsed();

    let start = Instant::now();
    for _ in 0..ITERATIONS {
        black_box(grayscale_rust(&image)?);
    }
    let rust_elapsed = start.elapsed();

    println!("C path:    {:?} per iteration", c_elapsed / ITERATIONS as u32);
    println!(
        "Rust path: {:?} per iteration",
        rust_elapsed / ITERATIONS as u32
    );

    Ok(())
}
