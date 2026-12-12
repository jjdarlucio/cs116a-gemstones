// Stores the image pixels and saves them as a PNG.
pub struct Film {
    // Resolution in pixels; these dimensions should be positive.
    width: u32,
    height: u32,

    // RGB pixels stored row by row, starting at the top-left.
    pixels: Vec<[u8; 3]>,
}

impl Film {
    // Create an image with every pixel initially black.
    pub fn new(width: u32, height: u32) -> Self {
        // Repeat the black pixel width * height times; collection sizes use usize.
        let pixels = vec![[0, 0, 0]; width as usize * height as usize];

        Self {
            width,
            height,
            pixels,
        }
    }
    // Set a pixel's RGB color; (0, 0) is the top-left corner.
    pub fn set_pixel(&mut self, x: u32, y: u32, color: [u8; 3]) {
        assert!(x < self.width && y < self.height, "Pixel out of bounds");

        // Skip y complete rows, then advance x pixels within that row.
        let index = y as usize * self.width as usize + x as usize;
        self.pixels[index] = color;
    }

    // Read the RGB color stored at a pixel.
    pub fn get_pixel(&self, x: u32, y: u32) -> [u8; 3] {
        assert!(x < self.width && y < self.height, "Pixel out of bounds");

        // Skip y complete rows, then advance x pixels within that row.
        let index = y as usize * self.width as usize + x as usize;
        self.pixels[index]
    }
    // Save the film's RGB pixels to an image file. Use a .png filename.
    pub fn save(&self, path: &str) -> image::ImageResult<()> {
        // The image library expects one continuous sequence of color bytes.
        let mut bytes = Vec::new();

        // Arrange the pixels as consecutive R, G, B bytes for the encoder.
        for pixel in &self.pixels {
            bytes.extend_from_slice(pixel);
        }

        // The filename extension selects PNG; Rgb8 describes three bytes per pixel.
        image::save_buffer(
            path,
            &bytes,
            self.width,
            self.height,
            image::ColorType::Rgb8,
        )
    }

    // Expose dimensions for rendering while keeping the stored fields private.
    pub fn width(&self) -> u32 {
        self.width
    }

    // Number of rows in the image.
    pub fn height(&self) -> u32 {
        self.height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_write_can_be_read_back() {
        let mut film = Film::new(4, 2);

        // Check a pixel away from the origin and its untouched neighbor.
        film.set_pixel(3, 1, [255, 0, 0]);

        assert_eq!(film.get_pixel(3, 1), [255, 0, 0]);
        assert_eq!(film.get_pixel(2, 1), [0, 0, 0]);
    }
}
