use embedded_font4::embed_font;
use embedded_font4::{Font, Glyph};

embed_font!(
    name = "REGULAR",
    path = "fonts/JetBrainsMono-Regular.ttf",
    // Unicode ASCII Characters
    // ref: https://www.rapidtables.com/code/text/unicode-characters.html
    character_range = 0x0020..0x007E
);

embed_font!(
    name = "FREQ",
    path = "fonts/JetBrainsMono-Bold.ttf",
    // Unicode ASCII Numerics
    // ref: https://www.rapidtables.com/code/text/unicode-characters.html
    character_range = 0x002D..0x003A,
    features(
        // Condenses the horizontal advance on numeric
        // and puncation glyphs to optimize them for
        // display of large numbers on small displays.
        condense_numerics = true
    )
);
