# embedded-font4

Rust library for compile-time modification and 4-bit rasterization of True-Type Fonts, intended for rendering antialiased fonts on memory-constrained embedded devices.

## Motivation

We have several designs in progress for small handheld-type devices that need efficient text rendering on small displays. We weren't quite happy with the jagged edges on the typical 1-bit-per-pixel font approach, so to get some prettier text we implemented the 4-bit (15 steps of opacity) approach of several other embedded UI frameworks.

![Example showing rendering of a few different font types](assets/image.png)

In particular, the `embedded-graphics` demo in the repo ties into our interest in writing firmware for portable handheld radios, with some projects in that vein coming in 2027.

The `condense_numerics` flag in the font macro is inspired by several open-source radio firmware projects that do that for efficient display of long numerical sequences on space-constrained displays.  

## Example

```rust
// Imports the macros, and types used by the code generated from them.
use embedded_font4::prelude::*;

// Macro loads the specified TTF font, strips down the character
// set and cleans out unused tables, rasterizes it, and then encodes
// the rasterized characters as 4-bit encoded pixels.
embed_font!(
    name = "REGULAR",
    // Path to the font file, relative to this file.
    path = "fonts/JetBrainsMono-Regular.ttf",
    // size in pixels
    size = 14,
    // Unicode ASCII Characters
    // ref: https://www.rapidtables.com/code/text/unicode-characters.html
    character_range = 0x20..0x70
    // and/or one or more: character = 0x41
    // or one: character_set = [0x41, 0x42, etc.]
);

// using the `image` feature:
fn main() {
    let image_a = FONT_REGULAR.render_glyph(0x41);
    image_a.save("uppercase_a.png").unwrap();
}

// Using the `embedded-graphics` feature:
fn main () {
    // do your embedded graphics setup...

    let background: Rgb565 = Rgb888::new(8, 13, 15).into();
    let text_primary: Rgb565 = Rgb888::new(240, 240, 240).into();

    display.clear(background);

    // Use the font style struct exported by the crate.
    let text_style = Font4FontStyle {
        font: &FONT_REGULAR,

        // By setting both background_color and text_color, we
        // get antialiasing against the background color.
        text_color: Some(text_primary),
        background_color: Some(background),
    };

    // Draw the time in the top center of the display
    Text::with_alignment(
        "14:29Z",
        Point::new(240 / 2, 2),
        &text_style,
        Alignment::Center,
    )
    .draw(&mut display)?;
}
```

## Contributing

### No LLM / No AI Policy

We do not use or accept LLM-generated content, whether those are code changes, prose in Pull Requests and documentation, translations, etc. We will close Pull Requests that appear to be entirely LLM generated, discussing the issue with the contributor and allowing them to rectify it at our discretion.

We take our time as project contributors to learn the code we're working with, learn the implications of the changes we make, and how that effects the larger project. LLMs do not have that consideration, so changes made by them are error-prone, and lack the forethought needed for meaningful change. 

### License

The programming components are licensed under either:
* Apache License, Version 2.0 (LICENSE-APACHE or http://www.apache.org/licenses/LICENSE-2.0)
* MIT license (LICENSE-MIT or http://opensource.org/licenses/MIT)

Any future hardware components would be licensed under the Strict CERN Open Hardware Licence (CERN-OHL-S - https://ohwr.org/cern_ohl_s_v2.txt).