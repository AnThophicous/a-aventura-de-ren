use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::WindowId;

use crate::application::ports::{ArchiveError, Library};

use super::art::Art;
use super::audio::Jukebox;
use super::controls::{Action, Controls};
use super::display::{Display, SCREEN_HEIGHT, SCREEN_WIDTH};
use super::image::Image;
use super::palette::color_table;
use super::screens::{Flow, Screen};

const FRAME: Duration = Duration::from_nanos(16_666_667);
const LONGEST_FRAME_SECONDS: f32 = 0.05;
const PIXELS_PER_NOTCH: f32 = 40.0;

pub fn run(library: Result<Library, ArchiveError>) -> Result<(), String> {
    let event_loop = EventLoop::new()
        .map_err(|error| format!("Não consegui falar com o sistema de janelas: {error}"))?;
    let mut shell = Shell::new(Screen::first(library));
    event_loop
        .run_app(&mut shell)
        .map_err(|error| format!("A janela do jogo parou de responder: {error}"))?;
    shell.breakdown.map_or(Ok(()), Err)
}

struct Shell {
    display: Option<Display>,
    jukebox: Option<Jukebox>,
    canvas: Image,
    art: Art,
    screen: Screen,
    controls: Controls,
    clock: Clock,
    is_visible: bool,
    frame_requested: bool,
    breakdown: Option<String>,
}

impl Shell {
    fn new(screen: Screen) -> Shell {
        Shell {
            display: None,
            jukebox: None,
            canvas: Image::blank(SCREEN_WIDTH, SCREEN_HEIGHT),
            art: Art::load(),
            screen,
            controls: Controls::default(),
            clock: Clock::new(),
            is_visible: true,
            frame_requested: false,
            breakdown: None,
        }
    }

    fn read_key(&mut self, event: KeyEvent) {
        if event.state == ElementState::Pressed
            && let Some(text) = &event.text
        {
            self.controls.type_text(text);
        }
        let PhysicalKey::Code(key) = event.physical_key else {
            return;
        };
        self.controls
            .register(key, event.state == ElementState::Pressed, event.repeat);
        if self.controls.take(Action::Fullscreen)
            && let Some(display) = &self.display
        {
            display.toggle_fullscreen();
        }
    }

    fn set_visible(&mut self, is_visible: bool) {
        if is_visible && !self.is_visible {
            self.clock.resume();
        }
        self.is_visible = is_visible;
    }

    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        self.frame_requested = false;
        let seconds = self.clock.lap();
        match self.screen.step(&mut self.controls, seconds) {
            Flow::Stay => {}
            Flow::Go(next) => self.screen = next,
            Flow::Quit => return event_loop.exit(),
        }
        self.controls.forget_presses();
        if let Some(jukebox) = &self.jukebox {
            jukebox.play(self.screen.theme());
        }
        self.screen.draw(&mut self.canvas, &self.art);
        let colors = color_table(self.screen.darkness(), self.clock.seconds());
        if let Some(display) = &mut self.display
            && let Err(reason) = display.show(&self.canvas, &colors)
        {
            self.breakdown = Some(reason);
            event_loop.exit();
        }
    }
}

impl ApplicationHandler for Shell {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.display.is_some() {
            return;
        }
        match Display::open(event_loop) {
            Ok(display) => {
                self.display = Some(display);
                self.jukebox = Some(Jukebox::open());
            }
            Err(reason) => {
                self.breakdown = Some(reason);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                self.screen.farewell();
                event_loop.exit();
            }
            WindowEvent::KeyboardInput { event, .. } => self.read_key(event),
            WindowEvent::MouseWheel { delta, .. } => self.controls.scroll(notches(delta)),
            WindowEvent::Focused(false) => self.controls.release_all(),
            WindowEvent::Occluded(is_hidden) => self.set_visible(!is_hidden),
            WindowEvent::RedrawRequested => self.frame(event_loop),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let Some(display) = &self.display else {
            return;
        };
        if !self.is_visible || self.frame_requested {
            event_loop.set_control_flow(ControlFlow::Wait);
            return;
        }
        let next_frame = self.clock.next_frame();
        if Instant::now() >= next_frame {
            display.request_frame();
            self.frame_requested = true;
            event_loop.set_control_flow(ControlFlow::Wait);
        } else {
            event_loop.set_control_flow(ControlFlow::WaitUntil(next_frame));
        }
    }
}

fn notches(delta: MouseScrollDelta) -> i32 {
    let lines = match delta {
        MouseScrollDelta::LineDelta(_, lines) => lines,
        MouseScrollDelta::PixelDelta(position) => position.y as f32 / PIXELS_PER_NOTCH,
    };
    -lines.signum() as i32
}

struct Clock {
    started: Instant,
    last_frame: Instant,
}

impl Clock {
    fn new() -> Clock {
        let now = Instant::now();
        Clock {
            started: now,
            last_frame: now,
        }
    }

    fn lap(&mut self) -> f32 {
        let now = Instant::now();
        let seconds = (now - self.last_frame).as_secs_f32();
        self.last_frame = now;
        seconds.min(LONGEST_FRAME_SECONDS)
    }

    fn next_frame(&self) -> Instant {
        self.last_frame + FRAME
    }

    fn resume(&mut self) {
        self.last_frame = Instant::now();
    }

    fn seconds(&self) -> f32 {
        self.started.elapsed().as_secs_f32()
    }
}
