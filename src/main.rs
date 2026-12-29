use image::ImageReader;
//use image_util::{destroy, grayscale_c, to_cimage, to_image_gray};
use image_util::grayscale_rust;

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
    /*    
    let cimage_img = to_cimage(img)?;


    let cimage_gray =  grayscale_c(cimage_img);
    destroy(cimage_img);

    let gray = to_image_gray(cimage_gray)?;
    destroy(cimage_gray);
    */
    let gray = grayscale_rust(img);
    gray?.save(output_path)?;

    Ok(())
}