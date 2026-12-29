use barcodes::{
    common::decode::{ImageDecoder, ImageView},
    twod::datamatrix::DataMatrix,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn detect(rgba: &[u8], width: u32, height: u32) -> Option<String> {
    let gray: Vec<u8> = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| ((p[0] as u32 * 77 + p[1] as u32 * 150 + p[2] as u32 * 29) >> 8) as u8)
        .collect();

    let image = ImageView::new(&gray, width as usize, height as usize).unwrap();
    let mut out = [0u8; 64];
    let decoded = DataMatrix::decode_image(&image, &mut out).ok()?;
    String::from_utf8(out[..decoded.len].to_vec()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detect_file(path: &str) -> Option<String> {
        let image = image::open(path).unwrap().to_rgba8();
        detect(&image, image.width(), image.height())
    }

    #[test]
    fn reads_real_frame() {
        assert_ne!(detect_file("testdata/frame.png"), None)
    }
}
