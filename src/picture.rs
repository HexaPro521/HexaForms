//! Pictures in questions: small JPEG files, as text inside the document and the web page.

use image::{DynamicImage, ImageDecoder, ImageReader, Limits, RgbImage, codecs::jpeg::JpegEncoder};
use serde::{Deserialize, Serialize};
use std::io::Cursor;
use std::sync::Arc;

/// Larger ones are shrunk: the page is sent around.
const LONGEST: u32 = 1100;

/// Base64 of a JPEG file, or nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub struct Picture(pub Arc<str>);
impl From<String> for Picture {
    fn from(t: String) -> Self {
        Picture(t.into())
    }
}
impl From<Picture> for String {
    fn from(p: Picture) -> Self {
        p.0.to_string()
    }
}

const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn to_text(b: &[u8]) -> String {
    let mut out = String::with_capacity(b.len() * 4 / 3 + 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i > c.len() { '=' } else { SIGNS[(n >> (18 - 6 * i) & 63) as usize] as char });
        }
    }
    out
}
fn from_text(t: &str) -> Option<Vec<u8>> {
    let t = t.trim_end_matches('=').as_bytes();
    let mut out = Vec::with_capacity(t.len() * 3 / 4);
    for c in t.chunks(4) {
        let mut n = 0u32;
        for s in c {
            n = n << 6 | SIGNS.iter().position(|x| x == s)? as u32;
        }
        n <<= 6 * (4 - c.len());
        out.extend_from_slice(&n.to_be_bytes()[1..c.len()]);
    }
    Some(out)
}

fn read(b: &[u8]) -> Result<DynamicImage, String> {
    let bad = |e: &dyn std::fmt::Display| format!("This picture cannot be read: {e}");
    let mut r = ImageReader::new(Cursor::new(b)).with_guessed_format().map_err(|e| bad(&e))?;
    let mut limits = Limits::default();
    (limits.max_image_width, limits.max_image_height, limits.max_alloc) = (Some(20_000), Some(20_000), Some(600_000_000));
    r.limits(limits);
    let mut d = r.into_decoder().map_err(|e| bad(&e))?;
    // Phones store how they were held.
    let turn = d.orientation().map_err(|e| bad(&e))?;
    let mut i = DynamicImage::from_decoder(d).map_err(|e| bad(&e))?;
    i.apply_orientation(turn);
    Ok(i)
}

impl Picture {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// From a picture file of any usual kind.
    pub fn from_file(b: &[u8]) -> Result<Picture, String> {
        let mut i = read(b)?;
        if i.width().max(i.height()) > LONGEST {
            i = i.resize(LONGEST, LONGEST, image::imageops::FilterType::Triangle);
        }
        // Paper is white, so what can be seen through becomes white.
        let i = i.to_rgba8();
        let flat = RgbImage::from_fn(i.width(), i.height(), |x, y| {
            let [r, g, b, a] = i.get_pixel(x, y).0;
            image::Rgb([r, g, b].map(|c| ((c as u32 * a as u32 + 255 * (255 - a as u32)) / 255) as u8))
        });
        let mut out = vec![];
        JpegEncoder::new_with_quality(&mut out, 82).encode_image(&flat).map_err(|e| e.to_string())?;
        Ok(Picture(to_text(&out).into()))
    }
    pub fn pixels(&self) -> Option<image::RgbaImage> {
        Some(read(&from_text(&self.0)?).ok()?.to_rgba8())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_and_back() {
        for (b, t) in [(&b""[..], ""), (b"f", "Zg=="), (b"fo", "Zm8="), (b"foo", "Zm9v"), (b"foobar", "Zm9vYmFy"), (&[0xFB, 0xFF], "+/8=")] {
            assert_eq!(to_text(b), t);
            assert_eq!(from_text(t).unwrap(), b);
        }
        assert!(from_text("a b!").is_none() && from_text("A").is_some_and(|b| b.is_empty()));
    }
    #[test]
    fn pictures_are_shrunk_and_white_below() {
        let mut png = Cursor::new(vec![]);
        let i = image::RgbaImage::from_fn(2200, 600, |x, _| image::Rgba(if x < 1100 { [200, 0, 0, 255] } else { [0, 0, 0, 0] }));
        i.write_to(&mut png, image::ImageFormat::Png).unwrap();
        let p = Picture::from_file(png.get_ref()).unwrap();
        let i = p.pixels().unwrap();
        assert_eq!(i.dimensions(), (1100, 300));
        assert!(i.get_pixel(100, 100).0[0] > 190 && i.get_pixel(100, 100).0[1] < 12 && i.get_pixel(1000, 100).0[2] > 250);
        assert!(p.0.len() < 40_000);
        assert!(Picture::from_file(b"no picture").is_err() && Picture("QUJD".to_string().into()).pixels().is_none());
    }
}
