#![cfg_attr(not(feature = "std"), no_std)]

// Re-export the macros.
pub use embedded_font4_macros::*;

/// Holds references to where the glyph is located in the associated
/// packed data, and positional data for rendering.
pub struct Glyph {
    /// Offset in bytes into the
    /// packed data for the glyph.
    offset: u16,

    /// Width, height, and x offset from baseline
    /// encoded into a shared u16 for efficiency.
    ///
    /// Width: 6-bits
    /// Height 6-bits
    /// X Position: signed 4-bits
    whx: u16,

    /// The horizontal advance and Y position, encoded
    /// into a shared u16 for efficiency.
    ///
    /// Advance: 6-bits
    /// Y Position: signed 7-bits
    ay: u16,
}

impl Glyph {
    /// Const constructor for a glyph.
    ///
    /// This is called by the generated font data so the glyph is built at compile-time.
    pub const fn new(
        offset: u16,
        width: u8,
        height: u8,
        position_x: i8,
        position_y: i8,
        advance: u8,
    ) -> Self {
        // Width and hgeight are 6-bit unsigned integers
        assert!(width < 64, "glyph is too wide >64");
        assert!(height < 64, "glyph is too tall >64");

        // Advance is a 6-bit integer
        assert!(advance < 64, "glyph advance is too far >64");

        // X is a signed 4-bit integer
        assert!(
            position_x >= -8 && position_x < 8,
            "glyph x position is too large 8 < x >= -8"
        );

        // Y is a signed 7-bit integer
        assert!(
            position_y >= -64 && position_y < 64,
            "glyph y position is too large 64 < x >= -64"
        );

        Glyph {
            offset,
            whx: width as u16 | (height as u16) << 6 | (position_x as u16) << 12,
            ay: advance as u16 | ((position_y as u16) & 127) << 6,
        }
    }

    /// The width of the glyph.
    #[inline(always)]
    pub fn width(&self) -> i32 {
        (self.whx & 0x3F) as i32
    }

    /// The height of the glyph.
    #[inline(always)]
    pub fn height(&self) -> i32 {
        (self.whx >> 6 & 0x3F) as i32
    }

    /// The X position offset from the baseline.
    #[inline(always)]
    pub fn position_x(&self) -> i32 {
        (self.whx as i16 >> 12) as i32
    }

    /// The Y position offset from the baseline.
    #[inline(always)]
    pub fn position_y(&self) -> i32 {
        ((self.ay << 3) as i16 >> 9) as i32
    }

    /// The horizontal advance from this glyph to the next.
    #[inline(always)]
    pub fn advance(&self) -> i32 {
        (self.ay & 0x3F) as i32
    }

    /// The count in bytes of the glyph's 4-bit packed data.
    #[inline(always)]
    pub fn bytes(&self) -> i32 {
        // / 2 to go from 1 pixel-per-byte to 2 pixels-per-byte.
        (self.width() * self.height()) / 2
    }
}

/// Collation of all the data associated with a font,
/// including the packed pixel data and the glyphs.
pub struct Font {
    /// The packed pixel data for the font.
    ///
    /// This is a static pointer to the associated data
    /// generated along with this font declaration.
    ///
    /// This is decoded based on the glyph defined below.
    pub data: &'static [u8],

    /// The glyphs defined in the font.
    pub glyphs: &'static [Glyph],

    /// The run-length encoded unicode-codepoints to glyph index mapping table.
    pub codepoints: &'static [u16],
}

impl Font {
    /// Takes a unicode codepoint, and attempts to locate it in the
    /// run-length encoded codepoint to glyph mapping table.
    pub fn glyph_index(&self, c: u32) -> Option<usize> {
        let mut i = 0;

        for &[first, n] in self.codepoints.as_chunks::<2>().0 {
            // Get the offset from the character entry in
            // `first` to the codepoint being looked up.
            let k = c.wrapping_sub(first as u32);

            // If the offset is smaller then the stored run-length, then
            // we can calculate the glyph table ID with this entry.
            if k < n as u32 {
                return Some(i + k as usize);
            }

            // Otherwise, keep looking..
            i += n as usize;
        }

        None
    }

    /// Attempts to look up the glyph associated with a unicode codepoint.
    pub fn glyph(&self, c: u32) -> Option<&Glyph> {
        self.glyphs.get(self.glyph_index(c)?)
    }

    /// Returns true if the specific unicode codepoint exists in the font.
    pub fn has_codepoint(&self, c: char) -> bool {
        self.glyph(c as u32).is_some()
    }
}

#[cfg(test)]
mod tests {
    use crate::Font;

    #[test]
    fn rle_encoding() {
        // A, B, C
        // a, b, c
        // ref: https://www.rapidtables.com/code/text/unicode-characters.html?u=0041
        const CODEPOINTS_RLE: [u16; 4] = [0x41, 3, 0x61, 3];

        let font = Font {
            data: &[],
            glyphs: &[],
            codepoints: &CODEPOINTS_RLE,
        };

        // Check that the first RLE block is decoded correctly.
        assert_eq!(font.glyph_index(0x41), Some(0));
        assert_eq!(font.glyph_index(0x42), Some(1));
        assert_eq!(font.glyph_index(0x43), Some(2));

        // Check that the second RLE block is decoded correctly.
        assert_eq!(font.glyph_index(0x61), Some(3));
        assert_eq!(font.glyph_index(0x62), Some(4));
        assert_eq!(font.glyph_index(0x63), Some(5));
    }
}
