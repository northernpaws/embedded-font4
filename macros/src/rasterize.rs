//! Tools for rasterizing the TTF font.

use std::str::FromStr;

use proc_macro2::{Literal, TokenStream};

use quote::{ToTokens, format_ident, quote};
use rusttype::{Font, Point, Scale};

/// Holds data about a glyph required to render it, gathered during rasturization.
struct Glyph {
    codepoint: u32,

    /// Offset into the packed data for the glyph.
    offset: u16,
    /// Width of the glyph in pixels.
    width: u8,
    /// Height of the glyph in pixels.
    height: u8,
    /// The x offset of the glyph.
    x: i8,
    /// The y offset of the glyph.
    y: i8,
    /// The horizontal advance of the glyph.
    advance: u8,
}

impl ToTokens for Glyph {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let offset = self.offset;
        let width = self.width;
        let height = self.height;
        let x = self.x;
        let y = self.y;
        let advance = self.advance;

        let char_comment = format!(" '{}'", char::from_u32(self.codepoint).unwrap());

        tokens.extend(quote! {
            #[doc=#char_comment]
            Glyph::new(#offset, #width, #height, #x, #y, #advance)
        });
    }
}

/// Takes in the bytes of a TTF font file, rasterizes it, and dumps
/// out a TokenStream for embedded into a Rust source file.
pub(crate) fn rasterize_to_rust(
    name: String,
    font_bytes: Vec<u8>,
    size: u8,
    codepoints: Vec<u32>,
) -> TokenStream {
    // Try to decode the TTF font from the byte.
    let font = Font::try_from_bytes(&font_bytes).expect("Error constructing Font");

    // Set the font scale in pixels to use.
    let mut scale = Scale::uniform(size as f32);

    // Adjust the scale using a tall character as reference.
    //
    // This fixes the output scale being shorter then the specified
    // scale due to allowances for acenders/decenders.
    //
    // TODO: This was having the opposite effect of making text taller then it needed to
    /*let ref_glyph = font.glyph('H').scaled(Scale::uniform(1.0));
    if let Some(bb) = ref_glyph.exact_bounding_box() {
        let scale_factor = size as f32 / bb.height();
        scale = Scale::uniform(scale_factor);
    } else {
        // May want to try other characters, like a 0 in the case of numeric fonts.
        //
        // Otherwise, this falls back to best-matched height as defined by rustype.
    }*/

    // Retrieve the vertical metrics of the
    // entire font for the requested scale.
    let v_metrics = font.v_metrics(scale);

    // The packed 4-bit pixel data.
    //
    // Each byte in the vector is 2 4-bit
    // pixels, with 12 steps of opacity.
    let mut packed_pixels: Vec<u8> = Vec::new();
    let mut packed_glyphs: Vec<Glyph> = Vec::new();

    // TODO: should have handling for processing all glyphs if there are no codepoints.
    // let glyph_ids = (0..font.glyph_count() as u16).map(GlyphId);
    // for glyph in font.glyphs_for(glyph_ids)

    // Loop over and rasterize each glyph.
    //
    // We currently do this based on the supplied list of unicode codepoints instead of
    // the glyph list, because it will reliably filter out extraneous glyphs.
    for c in &codepoints {
        let glyph = font.glyph(char::from_u32(*c).unwrap());

        let scaled_glyph = glyph.clone().scaled(scale);

        // Get the horizontal metrics for the glyph at the requested scale.
        let h_metrics = scaled_glyph.h_metrics();

        // Convert it to a positioned glyph so we can get a pixel bounding box.
        let positioned_glyph = scaled_glyph.positioned(Point {
            x: 0.0,
            y: v_metrics.ascent,
        });

        // Record where the first pixel is in the packed data.
        let packed_offset = packed_pixels.len();

        if let Some(bounding_box) = positioned_glyph.pixel_bounding_box() {
            // let width = (bounding_box.max.x - bounding_box.min.x).max(1) as u32;
            // let height = (v_metrics.ascent - v_metrics.descent).ceil().max(1.0) as u32;
            let width = (bounding_box.max.x - bounding_box.min.x) as u32;
            let height = (bounding_box.max.y - bounding_box.min.y) as u32;

            let mut pixels: Vec<f32> = Vec::new();
            pixels.resize(width as usize * height as usize, 0.0);

            // Draw the glyph into the image per-pixel by using the draw closure
            positioned_glyph.draw(|x, y, v| {
                if x >= width as u32 {
                    panic!(
                        "{}: x={} is bigger then expected glyph width={}",
                        glyph.id().0,
                        x,
                        width
                    );
                }

                if y >= height as u32 {
                    panic!(
                        "{}: y={} is bigger then expected glyph height={}",
                        glyph.id().0,
                        y,
                        height
                    );
                }

                // Index it just in case draw() doesn't loop over
                // the glyph in a predictable manner.
                //
                // You'd think it would, but there where some issues.
                pixels[(y * width + x) as usize] = v;
            });

            // Pack the pixels from the glyph into 4-bit intensity values.
            packed_pixels.append(&mut vec_pack4(pixels));

            // TODO: Not ideal to cap it, but some characters are resulting
            // in very large widths that aren't reasonable.
            let x = if bounding_box.min.x >= 8 {
                println!(
                    "'{}': glyph x position is too large, got {}, needs x >= -8 && x < 8, will be truncated",
                    char::from_u32(*c).unwrap(),
                    bounding_box.min.x
                );

                7
            } else {
                bounding_box.min.x
            };

            let y = bounding_box.min.y;

            // Y is a signed 7-bit integer
            assert!(
                y >= -64 && y < 64,
                "glyph y position is too large 64 < {} >= -64",
                y
            );

            // SAFETY: We can generally assume that the offset will be under u16, width and
            //  height under u8, etc. but this should probably be checked at some point.
            packed_glyphs.push(Glyph {
                codepoint: *c,
                offset: packed_offset as u16,
                width: width as u8,
                height: height as u8,
                advance: h_metrics.advance_width as u8,
                x: x as i8,
                y: y as i8,
            });
        }
    }

    let bytes_ident = format_ident!("FONT_{}_BYTES", name.to_uppercase());
    let glyphs_ident = format_ident!("FONT_{}_GLYPHS", name.to_uppercase());
    let codes_ident = format_ident!("FONT_{}_CODES", name.to_uppercase());
    let font_ident = format_ident!("FONT_{}", name.to_uppercase());

    let packed_bytes = packed_pixels.len();
    let packed_glyphs_count = packed_glyphs.len();

    // Iterate over the packed glyphs, and extract their unicode codepoints to use for mapping.
    let glyph_codepoints_raw = &packed_glyphs.iter().map(|g| g.codepoint).collect();
    // These then get run-length encoded so that the unicode lookup table uses significantly less
    // bytes then it otherwise would as a raw lookup table.
    let glyph_codepoints_rle: Vec<u16> = rle_codepoints(glyph_codepoints_raw);
    let glyph_codepoints_count = glyph_codepoints_rle.len();

    // To nicely write the resulting values, we convert them into hexidecimal format with 0xXXXX.
    let packed_pixels_hex: Vec<Literal> = packed_pixels
        .iter()
        .map(|v| Literal::from_str(&format!("0x{:02X}", v)).unwrap())
        .collect();

    let line_height = (v_metrics.ascent + v_metrics.descent) as u8;

    quote! {
        /// Packed 4-bit pixel data for font, #packed_glyphs_count packed glyphs.
        static #bytes_ident: [u8; #packed_bytes] = [
            #(#packed_pixels_hex),*
        ];

        /// The list of #packed_glyphs_count glyphs defined in the font.
        static #glyphs_ident: [Glyph; #packed_glyphs_count] = [
            #(#packed_glyphs),*
        ];

        /// The unicode codepoints associated with a glyph at that position.
        static #codes_ident: [u16; #glyph_codepoints_count] = [
            #(#glyph_codepoints_rle),*
        ];

        /// The font definition.
        pub static #font_ident: Font = Font {
            data: &#bytes_ident,
            glyphs: &#glyphs_ident,
            codepoints: &#codes_ident,
            line_height: #line_height,
        };

    }
    .into()
}

/// Takes in a vec of font pixel coverage values, converts them
/// into 4-bit values, and then encodes them as packed bytes.
fn vec_pack4(bytes: Vec<f32>) -> Vec<u8> {
    bytes
        // We compress 2 values into 1 byte (8 bits), with
        // 4-bits for each value, so loop over 2 at-a-time.
        .chunks(2)
        .map(|values| {
            // Convert the floating point "coverage" value
            // to a 15-step 4-bit integer value.
            let high = (values[0] * 15.0) as u8;

            // If there is no second value (we've reached the
            // end of the vec), then we just encode a 0.
            //
            // This is so that the start/end of glyphs in a packed
            // 4-bit slice always land on byte-boundaries, making
            // access less complicated.
            //
            // This does mean we're using more bytes then we technically
            // need to, but it makes the decoding a bit easier. On a full
            // ASCII character set at 32px this is only a 13 byte overrun
            // so it's not too bad.
            let low = if values.len() == 2 {
                (values[1] * 15.0) as u8
            } else {
                0
            };

            // Pack the two 4-bit pixels into a byte.
            (high << 4) | (low & 0x0F)
        })
        .collect()
}

/// Run-length encode the codepoints to save on memory.
fn rle_codepoints(codepoints: &Vec<u32>) -> Vec<u16> {
    let mut runs: Vec<(u16, u16)> = Vec::new();

    // Collapse consecutive runs of unicode characters
    // into (start, length) tuples.
    //
    // For example, ['A', 'B', 'C'] effectively becomes
    // [['A', 3]], indicating that the 'A' and the 2
    // characters imeddiatly following that index are
    // encoded sequentially.
    //
    // This is technically Run-length encoding, even if
    // not a traditional implementation.
    for code in codepoints {
        // u32 is really much bigger then needed, but we should
        // update the upstream code to use u16 all the way through.
        let code = *code as u16;

        if let Some(last) = runs.last_mut()
            && last.0 + last.1 == code
        {
            // Increment the count.
            last.1 += 1;
        } else {
            runs.push((code, 1));
        }
    }

    runs.iter().map(|r| [r.0, r.1]).flatten().collect()
}
