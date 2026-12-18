use std::cmp::min;

use fontdue::Font;
use image::ImageBuffer;

fn main() {
    let mut buf = ImageBuffer::new(256, 256);
    for (x, y, pixel) in buf.enumerate_pixels_mut() {
        *pixel = image::Rgb([(255-x) as u8, min(x as u8, u8::MAX), min(y as u8, u8::MAX)]);
    }
    buf.save("test.png").unwrap();
}
