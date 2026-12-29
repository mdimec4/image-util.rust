use image::ImageReader;
use image_util::{destroy, grayscale_c, grayscale_rust, to_cimage, to_image_gray};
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
        let cimage = to_cimage(image.clone())?;
        let cimage_gray = grayscale_c(cimage);

        let gray_result = to_image_gray(cimage_gray);
        destroy(cimage_gray);
        destroy(cimage);

        black_box(gray_result?);
    }
    let c_elapsed = start.elapsed();

    let start = Instant::now();
    for _ in 0..ITERATIONS {
        black_box(grayscale_rust(image.clone())?);
    }
    let rust_elapsed = start.elapsed();

    println!("C path:    {:?} per iteration", c_elapsed / ITERATIONS as u32);
    println!(
        "Rust path: {:?} per iteration",
        rust_elapsed / ITERATIONS as u32
    );

    Ok(())
}
