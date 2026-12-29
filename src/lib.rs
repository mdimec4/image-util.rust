use image::{GenericImageView, DynamicImage, RgbImage, RgbaImage, GrayImage};


#[repr(C)]
pub struct CImage {
    pub data: *mut u8,
    pub width: u32,
    pub height: u32,
    pub channels: u8,
}

extern "C" {
    fn cimage_create(width: u32, height: u32, channels: u8) -> *mut CImage;
    fn cimage_destroy(image: *mut CImage);

    //fn cimage_create_ext_buff(width: u32, height: u32, channels: u8, data: *mut u8) -> *mut CImage;
    //fn cimage_destroy_ext_buff(image: *mut CImage);

    // fn cimage_clone(in_img: *const CImage) -> *mut CImage;
    fn cimage_grayscale_c(image: *const CImage) -> *mut CImage;
}

fn create(width: u32, height: u32, channels: u8) -> *mut CImage {
    unsafe {cimage_create(width, height, channels)}
}

pub fn destroy(image: *mut CImage) {
    unsafe { cimage_destroy(image) }
}
/*
fn create_ext_buff(width: u32, height: u32, channels: u8, data: *mut u8) -> *mut CImage {
    unsafe {cimage_create_ext_buff(width, height, channels, data)}
}

pub fn destroy_ext_buff(image: *mut CImage) {
    unsafe { cimage_destroy_ext_buff(image) }
}
*/

pub fn grayscale_c(image: *const CImage) -> *mut CImage {
    unsafe { cimage_grayscale_c(image) }
}

pub fn to_cimage(image: DynamicImage) -> Result<*mut CImage, Box<dyn std::error::Error>>
{
    let (width, height) = image.dimensions();
    let rgb = image.to_rgb8();

    let raw_bytes: &[u8] = rgb.as_raw();

    let cimage = create(width, height, 3);
    if cimage.is_null() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "failed to create *CImage",
        )
        .into());
    }

    unsafe {
        std::ptr::copy_nonoverlapping(
            raw_bytes.as_ptr(),
            (*cimage).data,
            raw_bytes.len(),
        )
    }

    Ok(cimage)
}

pub fn to_image_rgb(cimage: *const CImage) -> Result<RgbImage, Box<dyn std::error::Error>> {
    if cimage.is_null() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "NULL *CImage",
        )
        .into());
    }

    let (width, height, data, channels) = unsafe {
        ((*cimage).width, (*cimage).height, (*cimage).data, (*cimage).channels)
    };

    if channels != 3 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "3 channels expected for RGB!",
        )
        .into());
    }

    let len = (channels as usize)
    .checked_mul(width as usize)
    .and_then(|n| n.checked_mul(height as usize))
    .ok_or_else(|| std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        "image dimensions are too large",
    ))?;
    let mut raw_bytes = vec![0u8; len];

    unsafe {
        std::ptr::copy_nonoverlapping(
            data,
            raw_bytes.as_mut_ptr(),
            raw_bytes.len(),
        )
    }

    let rgb = RgbImage::from_raw(width, height, raw_bytes)
    .ok_or_else(|| std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        "invalid image dimensions or buffer",
    ))?;
    Ok(rgb)
}

pub fn to_image_rgba(cimage: *const CImage) -> Result<RgbaImage, Box<dyn std::error::Error>> {
    if cimage.is_null() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "NULL *CImage",
        )
        .into());
    }

    let (width, height, data, channels) = unsafe {
        ((*cimage).width, (*cimage).height, (*cimage).data, (*cimage).channels)
    };

    if channels != 4 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "4 channels expected for RGBA!",
        )
        .into());
    }

    let len = (channels as usize)
    .checked_mul(width as usize)
    .and_then(|n| n.checked_mul(height as usize))
    .ok_or_else(|| std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        "image dimensions are too large",
    ))?;
    let mut raw_bytes = vec![0u8; len];

    unsafe {
        std::ptr::copy_nonoverlapping(
            data,
            raw_bytes.as_mut_ptr(),
            raw_bytes.len(),
        )
    }

    let rgba = RgbaImage::from_raw(width, height, raw_bytes)
    .ok_or_else(|| std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        "invalid image dimensions or buffer",
    ))?;
    Ok(rgba)
}

pub fn to_image_gray(cimage: *const CImage) -> Result<GrayImage, Box<dyn std::error::Error>> {
    if cimage.is_null() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "NULL *CImage",
        )
        .into());
    }

    let (width, height, data, channels) = unsafe {
        ((*cimage).width, (*cimage).height, (*cimage).data, (*cimage).channels)
    };

    if channels != 1 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "1 channel expected for Gray Image!",
        )
        .into());
    }

    let len = (channels as usize)
    .checked_mul(width as usize)
    .and_then(|n| n.checked_mul(height as usize))
    .ok_or_else(|| std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        "image dimensions are too large",
    ))?;
    let mut raw_bytes = vec![0u8; len];

    unsafe {
        std::ptr::copy_nonoverlapping(
            data,
            raw_bytes.as_mut_ptr(),
            raw_bytes.len(),
        )
    }

    let gray = GrayImage::from_raw(width, height, raw_bytes)
    .ok_or_else(|| std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        "invalid image dimensions or buffer",
    ))?;
    Ok(gray)
}

pub fn grayscale_rust(image: DynamicImage) -> Result<GrayImage, Box<dyn std::error::Error>> {

    let (width, height) = image.dimensions();
    let rgb = image.to_rgb8();


    let len_gray = (width as usize)
    .checked_mul(height as usize)
    .ok_or_else(|| std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        "image dimensions are too large",
    ))?;
    let mut raw_bytes_gray = vec![0u8; len_gray];




    
    for (src_pix, dst_pix) in rgb.as_raw().chunks_exact(3).zip(raw_bytes_gray.chunks_exact_mut(1)) {
        let r = src_pix[0] as f32;
        let g = src_pix[1] as f32;
        let b = src_pix[2] as f32;
        let gray = (0.299 * r + 0.587 * g + 0.114 * b) as u8;
        dst_pix[0] = gray;
    }

    let gray = GrayImage::from_raw(width, height, raw_bytes_gray)
    .ok_or_else(|| std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        "invalid image dimensions or buffer",
    ))?;
        

    Ok(gray)
}