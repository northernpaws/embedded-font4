use embedded_font4::embed_font;
use embedded_font4::{Font, Glyph};

embed_font!(
    name = "SINGLE_A",
    path = "tests/fonts/JetBrainsMono-Regular.ttf",
    character = 0x41
);

embed_font!(
    name = "ASCII",
    path = "tests/fonts/JetBrainsMono-Regular.ttf",
    character_range = 0x20..0x73
);

#[test]
fn single_letter_data_length() {
    // Checks that when encoding a single letter, the resulting
    // data extracted as a glyph is the whole data.

    let glyph = FONT_SINGLE_A.glyph(0x41).expect("should be a glyph");
    println!("{}", glyph);

    let glyph_data = glyph.data(&FONT_SINGLE_A_BYTES);

    assert_eq!(
        glyph_data.len(),
        FONT_SINGLE_A_BYTES.len(),
        "font data should match the length of the glyph data encoded in it"
    );
}

#[test]
fn ascii_total_glyph_lengths_match_data_length() {
    assert_eq!(
        FONT_ASCII_GLYPHS.iter().map(|g| g.bytes()).sum::<usize>(),
        FONT_ASCII_BYTES.len(),
        "font data length should match the length of all the glyph bytes combined"
    );
}
