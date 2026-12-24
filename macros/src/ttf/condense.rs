//! Utilities for condensing the horizontal character advance and character
//! width to display some strings more efficiently on small displays.

use write_fonts::{
    FontBuilder,
    from_obj::ToOwnedTable,
    read::{FontRef, TableProvider, tables::glyf::CurvePoint},
    tables::{
        glyf::{Anchor, Contour, GlyfLocaBuilder, Glyph},
        hmtx::Hmtx,
        vmtx::LongMetric,
    },
    types::GlyphId,
    validate::Validate,
};

/// Condenses numeric and punctuation characters together.
pub(crate) fn condense_numerics(font_bytes: Vec<u8>, digit_advance: u16) -> Vec<u8> {
    let font = FontRef::new(&font_bytes).unwrap();

    // Character codes to glyph index mapping table.
    let cmap = font.cmap().unwrap();

    // Glyph Data table.
    let loca = font.loca(None).unwrap();
    let glyf = font.glyf().unwrap();

    // We'll also need to build a new glfy table with shifted x offsets.
    let mut glyf_builder = GlyfLocaBuilder::new();

    // Horizontal metrics table.
    let mut hmtx: Hmtx = font.hmtx().unwrap().to_owned_table();

    let num_glyphs = font.maxp().unwrap().num_glyphs() as u32;

    // Loop over the glyphs in the font.
    for c in 0..num_glyphs {
        let glyph_id = GlyphId::from(c);
        let gid_idx = glyph_id.to_u32() as usize;

        // We need horizontal metrics for all characters to condense.
        if hmtx.h_metrics.len() < gid_idx {
            panic!("hmtx table entries are missing!");
        }

        // Get the glyph outline data from the `glyf` table.
        let Some(glyph_glfy) = loca.get_glyf(glyph_id, &glyf).unwrap() else {
            // Some characters may not have data in there, so we'll skip them
            glyf_builder.add_glyph(&Glyph::Empty).unwrap();

            continue;
        };

        let mut owned_glyph: Glyph = glyph_glfy.to_owned_table();

        let Some(metric) = hmtx.h_metrics.get_mut(gid_idx) else {
            panic!("no metric!");
        };

        // TODO: condence this down...
        let mut is_numeric: bool = false;
        for i in 0x0030_u32..=0x0039_u32 {
            if let Some(codepoint_glyph) = cmap.map_codepoint(i) {
                if glyph_id == codepoint_glyph {
                    is_numeric = true;
                }
            }
        }

        // Special handling for 0-9
        if is_numeric {
            // Adjust the horizontal advance down by the value specifed in the function call.
            let dx = (-(metric.advance as f32 - digit_advance as f32) / 2.0).floor() as u16;

            println!(
                "cargo::warning=shifting numberic metric for 0x{:04X} dx={}",
                c, dx
            );

            // Shift the character outline to the left.
            shift_glyph(&mut owned_glyph, dx as i16);

            metric.advance = digit_advance;

            // Adjust the left side bearing to be tight up against the glyph.
            metric.side_bearing = owned_glyph.bbox().unwrap().x_min;
        } else {
            // TODO: condence this down...
            let mut is_symbol: bool = false;
            for i in [b'.' as u32, b',' as u32, b':' as u32, b'-' as u32] {
                if let Some(codepoint_glyph) = cmap.map_codepoint(i) {
                    if glyph_id == codepoint_glyph {
                        is_symbol = true;
                    }
                }
            }

            // Different handling for special characters.
            if is_symbol {
                println!("cargo::warning=shifting symbol metric for 0x{:04X}", c);

                // font units each side of a narrow glyph's ink
                const MARGIN: i16 = 50;

                // Shift the character outline to the left.
                let x_min = owned_glyph.bbox().unwrap().x_min;
                shift_glyph(&mut owned_glyph, MARGIN - x_min);

                hmtx.h_metrics[gid_idx] = LongMetric {
                    advance: (owned_glyph.bbox().unwrap().x_max + MARGIN) as u16,
                    side_bearing: MARGIN,
                };
            }
        }

        // Add the modified glfy entry to our new table.
        glyf_builder.add_glyph(&owned_glyph).unwrap();
    }

    // Modify the space
    hmtx.h_metrics[cmap
        .map_codepoint(0x0020_u32)
        .expect("space codepoint")
        .to_u32() as usize] = LongMetric {
        advance: 280, // fixed spoace width
        side_bearing: 0,
    };

    // Build our new glyf and loca tables.
    let (new_glyf, new_loca, _loca_format) = glyf_builder.build();

    // Validate the modified hmtx table.
    hmtx.validate().unwrap();

    // Build a new font table using the modified tables, and write it out.
    let new_bytes = FontBuilder::new()
        .add_table(&hmtx)
        .unwrap()
        .add_table(&new_glyf)
        .unwrap()
        .add_table(&new_loca)
        .unwrap()
        .copy_missing_tables(font)
        .build();

    return new_bytes;
}

fn shift_glyph(glyph: &mut Glyph, dx: i16) {
    match glyph {
        // Simple glyphs need their curves shifted to the left.
        Glyph::Simple(simple_glyph) => {
            if simple_glyph.contours.len() > 0 {
                // Due to lacking some methods for getting Curve's out as a mut,
                // we need to re-build the countours list with the modifications.

                let mut countours: Vec<Contour> = Vec::new();

                for countour in &simple_glyph.contours {
                    // A Countour is a Vec<CurvePoint> underneath.
                    let mut curves: Vec<CurvePoint> = Vec::new();

                    for c in countour.iter() {
                        let mut curve = c.clone();
                        curve.x += dx;
                        curves.push(curve);
                    }

                    countours.push(curves.into());
                }

                simple_glyph.contours.clear();
                simple_glyph.contours = countours;
            }

            simple_glyph.recompute_bounding_box();
        }

        // Composite glyphs have an anchor that we can just shift to the left.
        Glyph::Composite(composite_glyph) => {
            for c in composite_glyph.components_mut() {
                match &mut c.anchor {
                    Anchor::Offset { x, y: _ } => {
                        *(x) += dx; // don't seem to hit this with JetBrains Mono
                        todo!();
                    }
                    Anchor::Point {
                        base: _,
                        component: _,
                    } => {
                        // can't really do anything here, don't think it'll get hit though.
                        todo!();
                    }
                }
            }
        }
        Glyph::Empty => {
            // nothing to do here
            todo!();
        }
    }
}
