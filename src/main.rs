use image::{open, RgbImage, ImageError};
use std::error::Error;
use untitled::{preprocess_yolo_letterbox, YoloInference, draw_detections, save_image};

const CONF_THRESH: f32 = 0.8;
const IOU_THRESH: f32 = 0.45;

fn read_image(path: &str) -> Result<RgbImage, ImageError> {
    let img = open(path)?.to_rgb8();
    Ok(img)
}

fn main() -> Result<(), Box<dyn Error>> {
    let image_path = "test/test.jpg";
    let model_path = "test/yolo11n.onnx";
    let output_path = "test/output.jpg";

    let img = read_image(image_path)?;
    let (orig_w, orig_h) = img.dimensions();
    println!("原图尺寸: ({}, {})", orig_w, orig_h);

    let (input_tensor, ratio, pad_w, pad_h) = preprocess_yolo_letterbox(&img, 640);
    println!(
        "预处理完成: tensor shape = {:?}, ratio = {}, pad_w = {}, pad_h = {}",
        input_tensor.dim(),
        ratio,
        pad_w,
        pad_h
    );

    let inference = YoloInference::new()?;
    let detections = inference.run(
        &input_tensor,
        model_path,
        CONF_THRESH,
        IOU_THRESH,
        ratio,
        pad_w,
        pad_h,
        orig_w,
        orig_h,
    )?;

    println!("检测结果数量: {}", detections.len());
    for (i, det) in detections.iter().enumerate() {
        println!(
            "#{}: cls={} score={:.2} box=({:.13},{:.13})-({:.13},{:.13})",
            i, det.class_id, det.score, det.x1, det.y1, det.x2, det.y2
        );
    }

    let mut output_img = img.clone();
    draw_detections(&mut output_img, &detections, None);
    save_image(&output_img, output_path)?;
    println!("结果图片已保存到: {}", output_path);

    Ok(())
}
