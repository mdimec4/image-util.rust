use image::{DynamicImage, GrayImage};
use std::marker::PhantomData;



#[repr(C)]
pub struct CImage {
    pub data: *mut u8,
    pub width: u32,
    pub height: u32,
    pub channels: u8,
}

pub struct CImageView<'a> {
    image: CImage,
    _lifetime: PhantomData<&'a [u8]>,
}

impl<'a> CImageView<'a> {
    pub fn new(
        data: &'a mut [u8],
        width: u32,
        height: u32,
        channels: u8,
    ) -> Self {
        Self {
            image: CImage {
                data: data.as_mut_ptr(),
                width,
                height,
                channels,
            },
            _lifetime: PhantomData,
        }
    }

    pub fn as_ptr(&self) -> *const CImage {
        &self.image
    }
}

extern "C" {
    fn cimage_grayscale_into(image: *const CImage, output: *mut u8) -> u8;
}


pub fn grayscale_c(image: &DynamicImage) -> Result<GrayImage, Box<dyn std::error::Error>> {

    let mut rgb = image.to_rgb8();

    let (width, height) = rgb.dimensions();

    let view = CImageView::new(
        rgb.as_mut(),
        width,
        height,
        3,
    );

    let mut output = vec![0u8; width as usize * height as usize];

    let ok = unsafe {
        cimage_grayscale_into(view.as_ptr(), output.as_mut_ptr())
    };
    if ok != 0 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "failed to convert to grayscale",
        )
        .into());
    }

    let gray = GrayImage::from_raw(width, height, output)
    .ok_or_else(|| std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        "invalid image dimensions or buffer",
    ))?;
    Ok(gray)
}

pub fn grayscale_rust(image: &DynamicImage) -> Result<GrayImage, Box<dyn std::error::Error>> {


    let rgb = image.to_rgb8();

    let (width, height) = rgb.dimensions();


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