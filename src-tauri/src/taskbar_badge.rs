use tauri::{image::Image, Manager};

const SIZE: usize = 32;

fn glyph(character: char) -> [u8; 5] {
    match character {
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        '3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        '6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b001, 0b001, 0b001],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        '+' => [0b000, 0b010, 0b111, 0b010, 0b000],
        _ => [0; 5],
    }
}

fn label(count: usize) -> String {
    if count > 99 {
        "99+".to_owned()
    } else {
        count.to_string()
    }
}

fn overlay(count: usize) -> Image<'static> {
    let label = label(count);
    let scale = if label.len() == 1 { 3 } else { 2 };
    let width = (label.len() * 4 - 1) * scale;
    let left = (SIZE - width) / 2;
    let top = (SIZE - 5 * scale) / 2;
    let mut pixels = vec![0; SIZE * SIZE * 4];

    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x as i32 - 15;
            let dy = y as i32 - 15;
            if dx * dx + dy * dy <= 15 * 15 {
                pixels[(y * SIZE + x) * 4..][..4].copy_from_slice(&[205, 28, 45, 255]);
            }
        }
    }

    for (index, character) in label.chars().enumerate() {
        for (row, bits) in glyph(character).iter().enumerate() {
            for col in 0..3 {
                if bits & (1 << (2 - col)) == 0 {
                    continue;
                }
                for sy in 0..scale {
                    for sx in 0..scale {
                        let x = left + (index * 4 + col) * scale + sx;
                        let y = top + row * scale + sy;
                        pixels[(y * SIZE + x) * 4..][..4].copy_from_slice(&[255, 255, 255, 255]);
                    }
                }
            }
        }
    }
    Image::new_owned(pixels, SIZE as u32, SIZE as u32)
}

pub fn set_count(app: &tauri::AppHandle, count: usize) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or("Main window unavailable")?;
    window
        .set_overlay_icon((count > 0).then(|| overlay(count)))
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::{label, overlay};

    #[test]
    fn labels_cap_at_ninety_nine() {
        assert_eq!(label(1), "1");
        assert_eq!(label(99), "99");
        assert_eq!(label(100), "99+");
        assert_eq!(overlay(100).rgba().len(), 32 * 32 * 4);
    }
}
