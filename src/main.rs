use fontdue::Font;
use image::ImageBuffer;

fn main() {
    let mut buf = ImageBuffer::new(800, 800);
    for (x, y, pixel) in buf.enumerate_pixels_mut() {
        *pixel = image::Rgb([u8::MAX, u8::MIN, u8::MIN]);
    }
    buf.save("test.png").unwrap();
}
