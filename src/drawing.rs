use crate::detection::Detection;
use image::{Rgb, RgbImage};

const COLORS: &[(u8, u8, u8)] = &[
    (255, 0, 0),
    (0, 255, 0),
    (0, 0, 255),
    (255, 255, 0),
    (255, 0, 255),
    (0, 255, 255),
    (128, 0, 0),
    (0, 128, 0),
    (0, 0, 128),
    (128, 128, 0),
    (128, 0, 128),
    (0, 128, 128),
    (192, 192, 192),
    (128, 128, 128),
    (153, 153, 255),
    (153, 51, 102),
    (255, 255, 204),
    (204, 255, 255),
    (102, 0, 102),
    (255, 128, 128),
    (0, 102, 204),
    (204, 204, 255),
    (0, 0, 128),
    (255, 0, 255),
    (255, 255, 0),
    (0, 255, 255),
    (128, 0, 128),
    (128, 0, 0),
    (0, 128, 128),
    (0, 0, 255),
    (0, 204, 255),
    (204, 255, 255),
    (204, 255, 204),
    (255, 255, 153),
    (153, 204, 255),
    (255, 153, 204),
    (204, 153, 255),
    (255, 204, 153),
    (51, 102, 255),
    (51, 204, 204),
    (153, 204, 0),
    (255, 204, 0),
    (255, 153, 0),
    (255, 102, 0),
    (102, 102, 153),
    (150, 150, 150),
    (0, 51, 102),
    (51, 153, 102),
    (0, 153, 0),
    (0, 153, 153),
    (0, 51, 0),
    (153, 51, 0),
    (153, 51, 102),
    (51, 51, 0),
    (153, 153, 51),
    (153, 153, 153),
    (102, 51, 0),
    (165, 42, 42),
    (0, 80, 100),
    (0, 0, 230),
    (119, 11, 32),
    (0, 0, 142),
    (0, 60, 100),
    (0, 0, 90),
    (0, 0, 230),
    (0, 80, 100),
    (0, 0, 70),
    (0, 0, 192),
    (250, 170, 30),
    (100, 170, 30),
    (220, 220, 0),
    (175, 116, 175),
    (250, 0, 30),
    (165, 42, 42),
    (255, 77, 255),
    (0, 226, 252),
    (182, 182, 255),
    (0, 82, 0),
    (120, 166, 157),
    (110, 76, 0),
    (174, 57, 255),
    (199, 100, 0),
    (72, 0, 118),
    (255, 179, 240),
    (0, 125, 92),
    (209, 0, 151),
    (188, 208, 182),
    (0, 220, 176),
    (255, 99, 164),
    (92, 0, 73),
    (133, 129, 255),
    (78, 180, 255),
    (0, 228, 0),
    (174, 255, 243),
    (45, 89, 255),
    (134, 134, 103),
    (145, 148, 174),
    (255, 208, 186),
    (197, 226, 255),
    (171, 134, 1),
    (109, 63, 54),
    (207, 138, 255),
    (151, 0, 95),
    (9, 80, 61),
    (84, 105, 51),
    (74, 65, 105),
    (166, 196, 102),
    (208, 195, 210),
    (255, 109, 65),
    (0, 143, 149),
    (179, 0, 194),
    (209, 99, 106),
    (5, 121, 0),
    (227, 255, 205),
    (147, 186, 208),
    (153, 69, 1),
    (3, 95, 161),
    (163, 255, 0),
    (119, 0, 170),
    (0, 182, 199),
    (0, 165, 120),
    (183, 130, 88),
    (95, 32, 0),
    (130, 114, 135),
    (110, 129, 133),
    (166, 74, 118),
    (219, 142, 185),
    (79, 210, 114),
    (178, 90, 62),
    (65, 70, 15),
    (127, 167, 115),
    (59, 105, 106),
    (142, 108, 45),
    (196, 172, 0),
    (95, 54, 80),
    (128, 76, 255),
    (201, 57, 1),
    (246, 0, 122),
    (191, 162, 208),
];

fn get_color(class_id: usize) -> (u8, u8, u8) {
    COLORS[class_id % COLORS.len()]
}

pub fn draw_detections(img: &mut RgbImage, detections: &[Detection], class_names: Option<&[&str]>) {
    for det in detections {
        let color = get_color(det.class_id);
        let rgb_color = Rgb([color.0, color.1, color.2]);

        let x1 = det.x1 as u32;
        let y1 = det.y1 as u32;
        let x2 = det.x2 as u32;
        let y2 = det.y2 as u32;

        let thickness = 2u32;
        let (width, height) = img.dimensions();

        for t in 0..thickness {
            let offset = t as i32;
            
            for x in x1..=x2.min(width.saturating_sub(1)) {
                let y_top = (y1 as i32 + offset).max(0) as u32;
                let y_bottom = (y2 as i32 - offset).max(0) as u32;
                
                if y_top < height {
                    img.put_pixel(x, y_top, rgb_color);
                }
                if y_bottom < height {
                    img.put_pixel(x, y_bottom, rgb_color);
                }
            }

            for y in y1..=y2.min(height.saturating_sub(1)) {
                let x_left = (x1 as i32 + offset).max(0) as u32;
                let x_right = (x2 as i32 - offset).max(0) as u32;
                
                if x_left < width {
                    img.put_pixel(x_left, y, rgb_color);
                }
                if x_right < width {
                    img.put_pixel(x_right, y, rgb_color);
                }
            }
        }

        if let Some(names) = class_names {
            if det.class_id < names.len() {
                let label = format!("{} {:.2}", names[det.class_id], det.score);
                draw_text(img, x1, y1.saturating_sub(15), &label, rgb_color);
            }
        } else {
            let label = format!("{} {:.2}", det.class_id, det.score);
            draw_text(img, x1, y1.saturating_sub(15), &label, rgb_color);
        }
    }
}

fn draw_text(img: &mut RgbImage, x: u32, y: u32, text: &str, color: Rgb<u8>) {
    let (width, height) = img.dimensions();
    let text_width = text.len() as u32 * 6;
    let text_height = 12u32;

    let bg_color = Rgb([0u8, 0u8, 0u8]);
    
    for dy in 0..text_height {
        let py = y + dy;
        if py >= height {
            break;
        }
        for dx in 0..text_width {
            let px = x + dx;
            if px >= width {
                break;
            }
            img.put_pixel(px, py, bg_color);
        }
    }

    for (i, ch) in text.chars().enumerate() {
        let px = x + (i as u32 * 6);
        if px >= width {
            break;
        }
        draw_char(img, px, y, ch, color);
    }
}

fn draw_char(img: &mut RgbImage, x: u32, y: u32, ch: char, color: Rgb<u8>) {
    let (width, height) = img.dimensions();
    let char_width = 5u32;
    let char_height = 7u32;

    let pattern = match ch {
        '0'..='9' => match ch {
            '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
            '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
            '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
            '3' => [0x0E, 0x11, 0x01, 0x06, 0x01, 0x11, 0x0E],
            '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
            '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
            '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
            '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
            '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
            '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
            _ => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        },
        'a'..='z' | 'A'..='Z' => match ch.to_ascii_uppercase() {
            'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
            'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
            'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
            'D' => [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E],
            'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
            'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
            'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0E],
            'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
            'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
            'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
            'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
            'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
            'M' => [0x11, 0x1B, 0x15, 0x11, 0x11, 0x11, 0x11],
            'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
            'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
            'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
            'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
            'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
            'S' => [0x0E, 0x11, 0x10, 0x0E, 0x01, 0x11, 0x0E],
            'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
            'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
            'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
            'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
            'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
            'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
            'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
            _ => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        },
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x06],
        ' ' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        '_' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F],
        _ => [0x1F, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x1F],
    };

    for dy in 0..char_height {
        let py = y + dy;
        if py >= height {
            break;
        }
        let dy_usize = dy as usize;
        if dy_usize >= pattern.len() {
            break;
        }
        let row = pattern[dy_usize];
        for dx in 0..char_width {
            let px = x + dx;
            if px >= width {
                break;
            }
            if (row >> (4 - dx)) & 1 != 0 {
                img.put_pixel(px, py, color);
            }
        }
    }
}

pub fn save_image(img: &RgbImage, path: &str) -> Result<(), image::ImageError> {
    img.save(path)
}
