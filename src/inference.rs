use crate::postprocess::postprocess_yolo_array;
use ndarray::{Array3, Array4, Ix3};
use onnxruntime::{
    environment::Environment,
    tensor::OrtOwnedTensor,
    GraphOptimizationLevel,
    LoggingLevel,
};
use std::error::Error;

pub struct YoloInference {
    environment: Environment,
}

impl YoloInference {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let environment = Environment::builder()
            .with_name("yolo-env")
            .with_log_level(LoggingLevel::Warning)
            .build()?;
        Ok(Self { environment })
    }

    pub fn run(
        &self,
        input: &Array4<f32>,
        model_path: &str,
        conf_thresh: f32,
        iou_thresh: f32,
        ratio: f32,
        pad_w: u32,
        pad_h: u32,
        orig_w: u32,
        orig_h: u32,
    ) -> Result<Vec<crate::detection::Detection>, Box<dyn Error>> {
        let mut session = self
            .environment
            .new_session_builder()?
            .with_optimization_level(GraphOptimizationLevel::Basic)?
            .with_number_threads(1)?
            .with_model_from_file(model_path)?;

        let input_tensor_values = vec![input.clone()];
        let outputs: Vec<OrtOwnedTensor<f32, _>> = session.run(input_tensor_values)?;

        let out0 = &outputs[0];
        let out0_array: Array3<f32> = out0
            .view()
            .to_owned()
            .into_dimensionality::<Ix3>()?;

        let detections = postprocess_yolo_array(
            &out0_array,
            conf_thresh,
            iou_thresh,
            ratio,
            pad_w,
            pad_h,
            orig_w,
            orig_h,
        );

        Ok(detections)
    }
}