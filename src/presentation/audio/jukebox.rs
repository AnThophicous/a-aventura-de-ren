use std::sync::Arc;

use cpal::Stream;

use super::device;
use super::request::Request;
use super::theme::Theme;

pub struct Jukebox {
    request: Arc<Request>,
    _stream: Option<Stream>,
}

impl Jukebox {
    pub fn open() -> Jukebox {
        let request = Arc::new(Request::default());
        let stream = device::open(request.clone());
        Jukebox {
            request,
            _stream: stream,
        }
    }

    pub fn play(&self, theme: Option<Theme>) {
        self.request.set(theme);
    }
}
