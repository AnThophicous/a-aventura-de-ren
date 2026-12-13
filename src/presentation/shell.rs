use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::WindowId;

use crate::application::ports::ArchiveError;
use crate::application::world_opening::WorldSource;

use super::art::Art;
use super::controls::{Action, Controls};
use super::display::{Display, SCREEN_HEIGHT, SCREEN_WIDTH};
use super::image::Image;
use super::palette::color_table;
use super::screens::{Flow, Screen};

pub const STEP_SECONDS: f32 = 1.0 / 60.0;

const STEP: Duration = Duration::from_nanos(16_666_667);
const MOST_STEPS_PER_FRAME: u32 = 6;

pub fn run(source: Result<WorldSource, ArchiveError>) -> Result<(), String> {
    let event_loop = EventLoop::new()
        .map_err(|error| format!("Não consegui falar com o sistema de janelas: {error}"))?;
    let mut shell = Shell::new(Screen::first(source));
    event_loop
        .run_app(&mut shell)
        .map_err(|error| format!("A janela do jogo parou de responder: {error}"))?;
    shell.breakdown.map_or(Ok(()), Err)
}

struct Shell {
    display: Option<Display>,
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
        for _ in 0..self.clock.steps_due() {
            match self.screen.step(&mut self.controls) {
                Flow::Stay => {}
                Flow::Go(next) => self.screen = next,
                Flow::Quit => return event_loop.exit(),
            }
            self.controls.forget_presses();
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
            Ok(display) => self.display = Some(display),
            Err(reason) => {
                self.breakdown = Some(reason);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput { event, .. } => self.read_key(event),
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

struct Clock {
    started: Instant,
    last_frame: Instant,
    backlog: Duration,
}

impl Clock {
    fn new() -> Clock {
        let now = Instant::now();
        Clock {
            started: now,
            last_frame: now,
            backlog: Duration::ZERO,
        }
    }

    fn steps_due(&mut self) -> u32 {
        let now = Instant::now();
        self.backlog += now - self.last_frame;
        self.last_frame = now;
        let due = (self.backlog.as_nanos() / STEP.as_nanos()) as u32;
        if due > MOST_STEPS_PER_FRAME {
            self.backlog = Duration::ZERO;
            return MOST_STEPS_PER_FRAME;
        }
        self.backlog -= STEP * due;
        due
    }

    fn next_frame(&self) -> Instant {
        self.last_frame + STEP.saturating_sub(self.backlog)
    }

    fn resume(&mut self) {
        self.last_frame = Instant::now();
        self.backlog = Duration::ZERO;
    }

    fn seconds(&self) -> f32 {
        self.started.elapsed().as_secs_f32()
    }
}
