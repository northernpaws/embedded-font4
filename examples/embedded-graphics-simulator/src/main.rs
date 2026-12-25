use embedded_font4::graphics::Font4FontStyle;
use embedded_graphics::{
    pixelcolor::{Rgb565, Rgb888},
    prelude::*,
    text::{Alignment, Text},
};

use embedded_graphics_simulator::{OutputSettings, SimulatorDisplay, SimulatorEvent, Window};

mod font;

fn main() -> Result<(), core::convert::Infallible> {
    // Simulate a popular st7789 320x240 LCD display.
    let mut display: SimulatorDisplay<Rgb565> = SimulatorDisplay::new(Size::new(240, 320));

    let mut window = Window::new("st7789", &OutputSettings::default());

    let background: Rgb565 = Rgb888::new(8, 13, 15).into();
    let text_primary: Rgb565 = Rgb888::new(240, 240, 240).into();
    let text_secondary: Rgb565 = Rgb888::new(136, 140, 144).into();

    display.clear(background);

    let text_style = Font4FontStyle {
        font: &font::FONT_UI_BOLD,
        text_color: Some(text_primary),
        background_color: Some(background),
    }; // MonoTextStyle::new(&FONT_6X9, Rgb565::WHITE);

    let text_style_sub = Font4FontStyle {
        font: &font::FONT_UI_REGULAR,
        text_color: Some(text_secondary),
        background_color: Some(background),
    };

    let text_style_freq = Font4FontStyle {
        font: &font::FONT_FREQ,
        text_color: Some(text_primary),
        background_color: Some(background),
    };

    let text_style_freq_minor = Font4FontStyle {
        font: &font::FONT_FREQ_MINOR,
        text_color: Some(text_secondary),
        background_color: Some(background),
    };

    Text::new("RX/TX", Point::new(5, 2), &text_style_sub).draw(&mut display)?;

    Text::with_alignment(
        "14:29Z",
        Point::new(240 / 2, 2),
        &text_style,
        Alignment::Center,
    )
    .draw(&mut display)?;

    Text::new("146.520", Point::new(10, 30), &text_style_freq).draw(&mut display)?;
    Text::new("00", Point::new(130, 44), &text_style_freq_minor).draw(&mut display)?;

    let bottom_baseline = 320 - 20;
    let botton_left_offset = 10;

    Text::new(
        "1",
        Point::new(botton_left_offset, bottom_baseline),
        &text_style,
    )
    .draw(&mut display)?;
    Text::new(
        "Recall",
        Point::new(botton_left_offset + 11, bottom_baseline),
        &text_style_sub,
    )
    .draw(&mut display)?;

    Text::new(
        "2",
        Point::new(botton_left_offset + 75, bottom_baseline),
        &text_style,
    )
    .draw(&mut display)?;
    Text::new(
        "Save",
        Point::new(botton_left_offset + 86, bottom_baseline),
        &text_style_sub,
    )
    .draw(&mut display)?;

    'running: loop {
        window.update(&display);

        for event in window.events() {
            match event {
                SimulatorEvent::Quit => break 'running,
                _ => {}
            }
        }
    }

    Ok(())
}
