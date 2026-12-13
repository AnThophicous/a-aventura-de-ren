use std::num::NonZeroU32;
use std::rc::Rc;

use softbuffer::{Context, Surface};
use winit::dpi::PhysicalSize;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Fullscreen, Window};

use super::image::Image;
use super::palette::ColorTable;

pub const SCREEN_WIDTH: i32 = 480;
pub const SCREEN_HEIGHT: i32 = 270;

const TITLE: &str = "A Aventura de Ren!";
const BORDER: u32 = 0x0b0a10;
const MONITOR_MARGIN: (u32, u32) = (64, 120);
const FALLBACK_SCALE: u32 = 2;

pub struct Display {
    window: Rc<Window>,
    surface: Surface<Rc<Window>, Rc<Window>>,
    surface_size: (u32, u32),
}

impl Display {
    pub fn open(event_loop: &ActiveEventLoop) -> Result<Display, String> {
        let scale = initial_scale(event_loop);
        let attributes = Window::default_attributes()
            .with_title(TITLE)
            .with_inner_size(screen_size(scale))
            .with_min_inner_size(screen_size(1));
        let window = Rc::new(
            event_loop
                .create_window(attributes)
                .map_err(|error| format!("Não consegui abrir a janela: {error}"))?,
        );
        let context = Context::new(window.clone()).map_err(describe)?;
        let surface = Surface::new(&context, window.clone()).map_err(describe)?;
        Ok(Display {
            window,
            surface,
            surface_size: (0, 0),
        })
    }

    pub fn request_frame(&self) {
        self.window.request_redraw();
    }

    pub fn toggle_fullscreen(&self) {
        let next = match self.window.fullscreen() {
            Some(_) => None,
            None => Some(Fullscreen::Borderless(None)),
        };
        self.window.set_cursor_visible(next.is_none());
        self.window.set_fullscreen(next);
    }

    pub fn show(&mut self, canvas: &Image, colors: &ColorTable) -> Result<(), String> {
        let size = self.window.inner_size();
        let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return Ok(());
        };
        if self.surface_size != (size.width, size.height) {
            self.surface.resize(width, height).map_err(describe)?;
            self.surface_size = (size.width, size.height);
        }
        let mut buffer = self.surface.buffer_mut().map_err(describe)?;
        upscale(
            canvas,
            colors,
            &mut buffer,
            (size.width as usize, size.height as usize),
        );
        self.window.pre_present_notify();
        buffer.present().map_err(describe)
    }
}

pub fn upscale(canvas: &Image, colors: &ColorTable, target: &mut [u32], size: (usize, usize)) {
    let (width, height) = size;
    let (canvas_width, canvas_height) = (canvas.width() as usize, canvas.height() as usize);
    let scale = (width / canvas_width).min(height / canvas_height).max(1);
    let shown_width = (canvas_width * scale).min(width);
    let shown_height = (canvas_height * scale).min(height);
    let left = (width - shown_width) / 2;
    let top = (height - shown_height) / 2;
    let bottom = top + shown_height;
    target[..top * width].fill(BORDER);
    target[bottom * width..].fill(BORDER);
    for (index, source) in canvas.rows().enumerate() {
        let first_line = top + index * scale;
        if first_line >= bottom {
            break;
        }
        let start = first_line * width;
        let line = &mut target[start..start + width];
        line[..left].fill(BORDER);
        line[left + shown_width..].fill(BORDER);
        for (cells, value) in line[left..left + shown_width].chunks_mut(scale).zip(source) {
            cells.fill(colors[*value as usize]);
        }
        for copy in (first_line + 1..first_line + scale).take_while(|line| *line < bottom) {
            target.copy_within(start..start + width, copy * width);
        }
    }
}

fn initial_scale(event_loop: &ActiveEventLoop) -> u32 {
    let monitor = event_loop
        .primary_monitor()
        .or_else(|| event_loop.available_monitors().next());
    monitor.map_or(FALLBACK_SCALE, |monitor| {
        let size = monitor.size();
        let across = size.width.saturating_sub(MONITOR_MARGIN.0) / SCREEN_WIDTH as u32;
        let down = size.height.saturating_sub(MONITOR_MARGIN.1) / SCREEN_HEIGHT as u32;
        across.min(down).max(1)
    })
}

fn screen_size(scale: u32) -> PhysicalSize<u32> {
    PhysicalSize::new(SCREEN_WIDTH as u32 * scale, SCREEN_HEIGHT as u32 * scale)
}

fn describe(error: softbuffer::SoftBufferError) -> String {
    format!("Não consegui desenhar na janela: {error}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presentation::palette::{Ink, color_table};

    #[test]
    fn the_picture_grows_by_whole_steps_and_stays_centered() {
        let mut canvas = Image::blank(4, 2);
        canvas.fill(Ink::Snow);
        canvas.paint(0, 0, Ink::Cherry);
        let colors = color_table(0.0, 0.0);
        let mut target = vec![0; 11 * 7];
        upscale(&canvas, &colors, &mut target, (11, 7));
        let at = |x: usize, y: usize| target[y * 11 + x];
        let red = colors[Ink::Cherry as usize];
        let white = colors[Ink::Snow as usize];
        assert_eq!(at(0, 0), BORDER);
        assert_eq!([at(1, 1), at(2, 1), at(1, 2), at(2, 2)], [red; 4]);
        assert_eq!(at(3, 1), white);
        assert_eq!(at(9, 5), BORDER);
        assert_eq!(at(8, 4), white);
        assert_eq!(at(10, 3), BORDER);
    }
}
