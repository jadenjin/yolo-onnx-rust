use image::{imageops::FilterType, Rgb, RgbImage};
use ndarray::Array4;

pub fn preprocess_yolo_letterbox(
    img: &RgbImage,
    size: u32,
) -> (Array4<f32>, f32, u32, u32) {
    let (w, h) = img.dimensions();

    let r = (size as f32 / w as f32).min(size as f32 / h as f32);
    let new_unpad_w = (w as f32 * r).round() as u32;
    let new_unpad_h = (h as f32 * r).round() as u32;

    let resized = image::imageops::resize(
        img,
        new_unpad_w,
        new_unpad_h,
        FilterType::Lanczos3,
    );

    let pad_color = Rgb([114u8, 114u8, 114u8]);
    let mut letterboxed = RgbImage::from_pixel(size, size, pad_color);

    let pad_w = (size - new_unpad_w) / 2;
    let pad_h = (size - new_unpad_h) / 2;

    for y in 0..new_unpad_h {
        for x in 0..new_unpad_w {
            let p = resized.get_pixel(x, y);
            letterboxed.put_pixel(x + pad_w, y + pad_h, *p);
        }
    }

    let mut input = Array4::<f32>::zeros((
        1,
        3,
        size as usize,
        size as usize,
    ));

    for y in 0..size {
        for x in 0..size {
            let pixel = letterboxed.get_pixel(x, y).0;
            let fy = y as usize;
            let fx = x as usize;

            input[[0, 0, fy, fx]] = pixel[0] as f32 / 255.0;
            input[[0, 1, fy, fx]] = pixel[1] as f32 / 255.0;
            input[[0, 2, fy, fx]] = pixel[2] as f32 / 255.0;
        }
    }

    (input, r, pad_w, pad_h)
}