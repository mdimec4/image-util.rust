use image::ImageReader;
use image_util::grayscale_rust;
// use image_util::grayscale_c;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Hello");

    let mut args = std::env::args_os().skip(1);

    let input_path = args.next().ok_or_else( || {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing input path")
    })?;

    let output_path = args.next().ok_or_else( || {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing output path")
    })?;

    let img = ImageReader::open(input_path)?.decode()?;

    let gray = grayscale_rust(&img);
    // let gray = grayscale_c(&img);
    gray?.save(output_path)?;

    Ok(())
}