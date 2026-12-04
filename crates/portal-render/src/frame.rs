use font8x8::{BASIC_FONTS, UnicodeFonts};
use std::{fs::File, io::BufWriter, path::Path};

pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}
impl Frame {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            rgba: vec![0; (width * height * 4) as usize],
        }
    }
    pub fn pixel(&mut self, x: i32, y: i32, color: [u8; 3]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let i = ((y as u32 * self.width + x as u32) * 4) as usize;
        self.rgba[i..i + 3].copy_from_slice(&color);
        self.rgba[i + 3] = 255;
    }
    pub fn clear(&mut self, color: [u8; 3]) {
        for pixel in self.rgba.as_chunks_mut::<4>().0 {
            pixel.copy_from_slice(&[color[0], color[1], color[2], 255]);
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: [u8; 3]) {
        for yy in y.max(0)..(y + h).min(self.height as i32) {
            for xx in x.max(0)..(x + w).min(self.width as i32) {
                self.pixel(xx, yy, color);
            }
        }
    }
    pub fn line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, color: [u8; 3]) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut error = dx + dy;
        loop {
            self.pixel(x0, y0, color);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * error;
            if e2 >= dy {
                error += dy;
                x0 += sx;
            }
            if e2 <= dx {
                error += dx;
                y0 += sy;
            }
        }
    }
    pub fn text(&mut self, x: i32, y: i32, text: &str, color: [u8; 3]) {
        for (i, c) in text.chars().enumerate() {
            if let Some(glyph) = BASIC_FONTS.get(c) {
                for (yy, bits) in glyph.iter().enumerate() {
                    for xx in 0..8 {
                        if bits & (1 << xx) != 0 {
                            self.pixel(x + i as i32 * 8 + xx, y + yy as i32, color);
                        }
                    }
                }
            }
        }
    }
    pub fn text_scaled(&mut self, x: i32, y: i32, text: &str, color: [u8; 3], scale: i32) {
        if scale <= 0 {
            return;
        }
        for (i, c) in text.chars().enumerate() {
            if let Some(glyph) = BASIC_FONTS.get(c) {
                for (yy, bits) in glyph.iter().enumerate() {
                    for xx in 0..8 {
                        if bits & (1 << xx) != 0 {
                            self.rect(
                                x + (i as i32 * 8 + xx) * scale,
                                y + yy as i32 * scale,
                                scale,
                                scale,
                                color,
                            );
                        }
                    }
                }
            }
        }
    }
    pub fn save_png(
        &self,
        path: &Path,
        description: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        let mut encoder =
            png::Encoder::new(BufWriter::new(File::create(path)?), self.width, self.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.add_text_chunk(
            "Software".into(),
            format!("portal-sim Rust {}", env!("CARGO_PKG_VERSION")),
        )?;
        encoder.add_text_chunk("Description".into(), description.to_owned())?;
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&self.rgba)?;
        writer.finish()?;
        Ok(())
    }
}
