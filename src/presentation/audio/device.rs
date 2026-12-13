use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    Device, FromSample, OutputCallbackInfo, Sample, SampleFormat, SizedSample, Stream,
    SupportedStreamConfig,
};

use super::engine::Engine;
use super::request::Request;

const CHUNK_FRAMES: usize = 256;
const FALLBACK_SEED: u64 = 0x5245_4E21;
const MONO_SHARE: f32 = 0.5;

pub fn open(request: Arc<Request>) -> Option<Stream> {
    let host = cpal::available_hosts()
        .into_iter()
        .find_map(|id| cpal::host_from_id(id).ok())?;
    let device = host.default_output_device()?;
    let config = device.default_output_config().ok()?;
    let channels = usize::from(config.channels());
    if channels == 0 {
        return None;
    }
    let engine = Engine::new(config.sample_rate() as f32, session_seed());
    let player = Player::new(engine, request, channels);
    let stream = match config.sample_format() {
        SampleFormat::F32 => build::<f32>(&device, &config, player),
        SampleFormat::I16 => build::<i16>(&device, &config, player),
        SampleFormat::U16 => build::<u16>(&device, &config, player),
        SampleFormat::I32 => build::<i32>(&device, &config, player),
        _ => None,
    }?;
    stream.play().ok()?;
    Some(stream)
}

fn build<T>(device: &Device, config: &SupportedStreamConfig, mut player: Player) -> Option<Stream>
where
    T: SizedSample + FromSample<f32>,
{
    device
        .build_output_stream(
            config.config(),
            move |data: &mut [T], _: &OutputCallbackInfo| player.fill(data),
            |_| {},
            None,
        )
        .ok()
}

fn session_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(FALLBACK_SEED, |elapsed| elapsed.as_nanos() as u64)
}

struct Player {
    engine: Engine,
    request: Arc<Request>,
    channels: usize,
    scratch: [[f32; 2]; CHUNK_FRAMES],
}

impl Player {
    fn new(engine: Engine, request: Arc<Request>, channels: usize) -> Player {
        Player {
            engine,
            request,
            channels,
            scratch: [[0.0; 2]; CHUNK_FRAMES],
        }
    }

    fn fill<T: Sample + FromSample<f32>>(&mut self, data: &mut [T]) {
        let requested = self.request.get();
        for block in data.chunks_mut(self.channels * CHUNK_FRAMES) {
            let frames = block.len() / self.channels;
            self.engine.render(requested, &mut self.scratch[..frames]);
            for (output, frame) in block.chunks_exact_mut(self.channels).zip(&self.scratch) {
                write_frame(output, *frame);
            }
        }
    }
}

fn write_frame<T: Sample + FromSample<f32>>(output: &mut [T], [left, right]: [f32; 2]) {
    match output {
        [mono] => *mono = T::from_sample((left + right) * MONO_SHARE),
        [first, second, others @ ..] => {
            *first = T::from_sample(left);
            *second = T::from_sample(right);
            others.iter_mut().for_each(|other| *other = T::EQUILIBRIUM);
        }
        [] => {}
    }
}

#[cfg(test)]
mod tests {
    use super::super::theme::Theme;
    use super::*;

    const RATE: f32 = 48_000.0;

    fn player(channels: usize, theme: Option<Theme>) -> Player {
        let request = Arc::new(Request::default());
        request.set(theme);
        Player::new(Engine::new(RATE, 5), request, channels)
    }

    #[test]
    fn silence_is_written_as_each_formats_own_zero() {
        let mut floats = vec![1.0f32; 1_000];
        player(2, None).fill(&mut floats);
        assert!(floats.iter().all(|sample| sample.abs() < 1.0e-9));
        let mut unsigned = vec![7u16; 1_000];
        player(2, None).fill(&mut unsigned);
        assert!(unsigned.iter().all(|sample| *sample == 32_768));
    }

    #[test]
    fn music_reaches_both_ears_and_leaves_extra_channels_silent() {
        let mut surround = vec![0.0f32; 6 * 48_000];
        player(6, Some(Theme::Title)).fill(&mut surround);
        let frames: Vec<&[f32]> = (0..48_000)
            .map(|index| &surround[index * 6..index * 6 + 6])
            .collect();
        assert!(frames.iter().any(|frame| frame[0] != 0.0));
        assert!(frames.iter().any(|frame| frame[1] != 0.0));
        assert!(
            frames
                .iter()
                .all(|frame| frame[2..].iter().all(|sample| *sample == 0.0))
        );
    }

    #[test]
    fn a_mono_device_gets_the_average_of_both_ears() {
        let mut mono = vec![0.0f32; 48_000];
        let mut stereo = vec![0.0f32; 2 * 48_000];
        player(1, Some(Theme::Night)).fill(&mut mono);
        player(2, Some(Theme::Night)).fill(&mut stereo);
        for (index, sample) in mono.iter().enumerate() {
            let expected = (stereo[2 * index] + stereo[2 * index + 1]) * 0.5;
            assert!((sample - expected).abs() < 1.0e-6);
        }
    }

    #[test]
    fn integer_devices_get_in_range_samples_without_wrapping() {
        let mut shorts = vec![0i16; 2 * 96_000];
        player(2, Some(Theme::Day)).fill(&mut shorts);
        assert!(shorts.iter().any(|sample| *sample != 0));
        assert!(shorts.iter().all(|sample| sample.unsigned_abs() < 32_768));
    }

    #[test]
    fn odd_buffer_sizes_are_filled_all_the_way() {
        let mut data = vec![9.0f32; 2 * 777 + 1];
        player(2, Some(Theme::Title)).fill(&mut data);
        assert_eq!(data[data.len() - 1], 9.0);
        assert!(data[..data.len() - 1].iter().all(|sample| *sample != 9.0));
    }
}
