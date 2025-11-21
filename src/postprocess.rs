use crate::detection::{Detection, nms};
use ndarray::Array3;

pub fn postprocess_yolo_array(
    output: &Array3<f32>,
    conf_thresh: f32,
    iou_thresh: f32,
    ratio: f32,
    pad_w: u32,
    pad_h: u32,
    orig_w: u32,
    orig_h: u32,
) -> Vec<Detection> {
    let (batch, num_ch, num_anchors) = output.dim();
    assert_eq!(batch, 1, "只处理 batch=1 的情况");

    let num_classes = num_ch - 4;
    let mut dets: Vec<Detection> = Vec::new();

    for i in 0..num_anchors {
        let cx = output[[0, 0, i]];
        let cy = output[[0, 1, i]];
        let w = output[[0, 2, i]];
        let h = output[[0, 3, i]];

        let mut best_score = 0.0f32;
        let mut best_class = 0usize;

        for cls in 0..num_classes {
            let raw = output[[0, 4 + cls, i]];
            let score = raw.max(0.0).min(1.0);
            if score > best_score {
                best_score = score;
                best_class = cls;
            }
        }

        if best_score < conf_thresh {
            continue;
        }

        let mut x1 = cx - w / 2.0;
        let mut y1 = cy - h / 2.0;
        let mut x2 = cx + w / 2.0;
        let mut y2 = cy + h / 2.0;

        x1 -= pad_w as f32;
        x2 -= pad_w as f32;
        y1 -= pad_h as f32;
        y2 -= pad_h as f32;

        x1 /= ratio;
        y1 /= ratio;
        x2 /= ratio;
        y2 /= ratio;

        x1 = x1.clamp(0.0, orig_w as f32);
        y1 = y1.clamp(0.0, orig_h as f32);
        x2 = x2.clamp(0.0, orig_w as f32);
        y2 = y2.clamp(0.0, orig_h as f32);

        if x2 <= x1 || y2 <= y1 {
            continue;
        }

        dets.push(Detection {
            x1,
            y1,
            x2,
            y2,
            score: best_score,
            class_id: best_class,
        });
    }

    nms(dets, iou_thresh)
}