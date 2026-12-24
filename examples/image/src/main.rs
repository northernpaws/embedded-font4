use embedded_font4::embed_font;
use embedded_font4::{Font, Glyph};

embed_font!(
    name = "REGULAR",
    path = "fonts/JetBrainsMono-Regular.ttf",
    // Unicode ASCII Characters
    // ref: https://www.rapidtables.com/code/text/unicode-characters.html
    character = 0x41
);

fn main() {
    let glyph = FONT_REGULAR.glyph(0x41).expect("should be a glyph");
    println!("{}", glyph);

    // Uppercase A
    let image_a = FONT_REGULAR.render_glyph(0x41);
    image_a.save("letter_a.png").unwrap();
}
