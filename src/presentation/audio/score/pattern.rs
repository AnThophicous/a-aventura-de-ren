#[derive(Clone, Copy)]
pub enum Voice {
    Bass,
    Alternate,
    Upper(u8),
    Strum,
}

#[derive(Clone, Copy)]
pub struct Hit {
    pub tick: u16,
    pub voice: Voice,
    pub velocity: f32,
}

pub const fn hit(tick: u16, voice: Voice, velocity: f32) -> Hit {
    Hit {
        tick,
        voice,
        velocity,
    }
}

pub type Pattern = &'static [Hit];

#[derive(Clone, Copy)]
pub struct Shake {
    pub tick: u16,
    pub velocity: f32,
}

pub const fn shake(tick: u16, velocity: f32) -> Shake {
    Shake { tick, velocity }
}

pub type Groove = &'static [Shake];
