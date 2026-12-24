use embedded_graphics::{
    mono_font::{MonoTextStyle, ascii::FONT_6X9},
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{Circle, Line, PrimitiveStyle, Rectangle},
    text::Text,
};

use embedded_graphics_simulator::{OutputSettings, SimulatorDisplay, SimulatorEvent, Window};

mod font;

fn main() -> Result<(), core::convert::Infallible> {
    // Simulate a popular st7789 320x240 LCD display.
    let mut display: SimulatorDisplay<Rgb565> = SimulatorDisplay::new(Size::new(240, 320));

    let mut window = Window::new("st7789", &OutputSettings::default());

    let line_style = PrimitiveStyle::with_stroke(Rgb565::WHITE, 1);
    let text_style = MonoTextStyle::new(&FONT_6X9, Rgb565::WHITE);

    Circle::new(Point::new(72, 8), 48)
        .into_styled(line_style)
        .draw(&mut display)?;

    Line::new(Point::new(48, 16), Point::new(8, 16))
        .into_styled(line_style)
        .draw(&mut display)?;

    Line::new(Point::new(48, 16), Point::new(64, 32))
        .into_styled(line_style)
        .draw(&mut display)?;

    Rectangle::new(Point::new(79, 15), Size::new(34, 34))
        .into_styled(line_style)
        .draw(&mut display)?;

    Text::new("Hello World!", Point::new(5, 5), text_style).draw(&mut display)?;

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
