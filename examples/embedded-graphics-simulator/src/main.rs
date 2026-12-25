use embedded_font4::graphics::Font4FontStyle;
use embedded_graphics::{
    pixelcolor::Rgb565,
    prelude::*,
    text::{Alignment, Text},
};

use embedded_graphics_simulator::{OutputSettings, SimulatorDisplay, SimulatorEvent, Window};

mod font;

fn main() -> Result<(), core::convert::Infallible> {
    // Simulate a popular st7789 320x240 LCD display.
    let mut display: SimulatorDisplay<Rgb565> = SimulatorDisplay::new(Size::new(240, 320));

    let mut window = Window::new("st7789", &OutputSettings::default());

    let text_style = Font4FontStyle {
        font: &font::FONT_UI_12_BOLD,
        text_color: Some(Rgb565::WHITE),
        background_color: Some(Rgb565::BLACK),
    }; // MonoTextStyle::new(&FONT_6X9, Rgb565::WHITE);

    let text_style_sub = Font4FontStyle {
        font: &font::FONT_UI_12_REGULAR,
        text_color: Some(Rgb565::CSS_GRAY),
        background_color: Some(Rgb565::BLACK),
    };

    Text::new("RX/TX", Point::new(5, 5), text_style_sub).draw(&mut display)?;

    Text::with_alignment(
        "14:29Z",
        Point::new(240 / 2, 5),
        text_style,
        Alignment::Center,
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
