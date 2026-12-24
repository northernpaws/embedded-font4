use image::{DynamicImage, ImageBuffer, Rgba};

impl super::Font {
    pub fn render_glyph(&self, codepoint: u32) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
        let glyph = self.glyph(codepoint).expect("a valid glyph");

        // Extract the data for the glyph from the packed font data.
        let data = glyph.data(self.data);

        // Sanity checks that should never fire during stable releases, but catch
        // if there is a problem somewhere in the encoding or decoding routines.
        assert!(
            data.len() == (glyph.width() * glyph.height()).div_ceil(2) as usize,
            "retrieved Glyph data should have been w*h/2, expected {}, got {}",
            (glyph.width() * glyph.height()).div_ceil(2),
            data.len()
        );

        // Create a new rgba image for the output.
        let mut image =
            DynamicImage::new_rgba8(glyph.width() as u32, glyph.height() as u32).to_rgba8();

        let mut x = 0;
        let mut y = 0;

        // Loop over the data and unpack it.
        for byte in data {
            // Unpack the two 4-bit pixels in the byte.
            //
            // Then we convert the 15-step 4-bit encoding
            // into the standard 255 RGB888 range.
            let high = (((byte >> 4) as u16 * 255) / 15) as u8;
            let low = (((byte & 0x0F) as u16 * 255) / 15) as u8;

            image.put_pixel(
                x,
                y,
                // Turn the coverage into an alpha value
                Rgba([255, 255, 255, high]),
            );

            x += 1;

            if x >= glyph.width() as u32 {
                x = 0;
                y += 1;
            }

            // To make the glyphs align with the byte-boundaries, sometimes
            // we encode a finishing 0 in the last 4-bits so glyph's don't
            // share a byte.
            if y >= glyph.height() as u32 {
                println!("break1 {}>{}", y, glyph.width());
                break;
            }

            image.put_pixel(
                x,
                y,
                // Turn the coverage into an alpha value
                Rgba([255, 255, 255, low]),
            );

            x += 1;

            if x >= glyph.width() as u32 {
                x = 0;
                y += 1;
            }

            if y >= glyph.height() as u32 {
                println!("break2");
                break;
            }
        }

        // Sanity checks that should never fire during stable releases, but catch
        // if there is a problem somewhere in the encoding or decoding routines.

        assert!(
            y >= glyph.height() as u32,
            "should have ended rendering at the bottom of the image {}<{}",
            y,
            glyph.height()
        );

        image
    }
}
