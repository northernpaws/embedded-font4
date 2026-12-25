use embedded_font4::prelude::*;

embed_font!(
    name = "UI_12_REGULAR",
    path = "fonts/JetBrainsMono-Regular.ttf",
    size = 12,
    // Unicode ASCII Characters
    // ref: https://www.rapidtables.com/code/text/unicode-characters.html
    character_range = 0x0020..0x007E
);

embed_font!(
    name = "UI_12_BOLD",
    path = "fonts/JetBrainsMono-Bold.ttf",
    size = 12,
    // Unicode ASCII Characters
    // ref: https://www.rapidtables.com/code/text/unicode-characters.html
    character_range = 0x0020..0x007E
);

embed_font!(
    name = "FREQ",
    path = "fonts/JetBrainsMono-Bold.ttf",
    size = 24,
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
