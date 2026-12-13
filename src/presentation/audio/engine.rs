use super::fade::Fade;
use super::performance::Performance;
use super::selector::Selector;
use super::synth::reverb::Reverb;
use super::theme::Theme;

const THEMES: usize = Theme::ALL.len();
const MASTER_GAIN: f32 = 0.85;
const KNEE: f32 = 0.8;
const SEED_STRIDE: u64 = 0x9E37_79B9;

pub struct Engine {
    performances: [Performance; THEMES],
    fades: [Fade; THEMES],
    selector: Selector,
    reverb: Reverb,
}

impl Engine {
    pub fn new(sample_rate: f32, seed: u64) -> Engine {
        Engine {
            performances: Theme::ALL.map(|theme| {
                let theme_seed = seed.wrapping_add(SEED_STRIDE * theme.index() as u64);
                Performance::new(theme.song(), sample_rate, theme_seed)
            }),
            fades: [Fade::new(sample_rate); THEMES],
            selector: Selector::new(sample_rate),
            reverb: Reverb::new(sample_rate),
        }
    }

    pub fn render(&mut self, requested: Option<Theme>, frames: &mut [[f32; 2]]) {
        let settled = self.selector.settle(requested, frames.len());
        self.steer(settled);
        for frame in frames.iter_mut() {
            *frame = self.next_frame();
        }
    }

    fn steer(&mut self, settled: Option<Theme>) {
        for theme in Theme::ALL {
            let index = theme.index();
            let is_wanted = settled == Some(theme);
            if is_wanted && self.fades[index].is_idle() {
                self.performances[index].restart();
            }
            self.fades[index].aim(is_wanted);
        }
    }

    fn next_frame(&mut self) -> [f32; 2] {
        let (mut left, mut right, mut send) = (0.0, 0.0, 0.0);
        for (performance, fade) in self.performances.iter_mut().zip(&mut self.fades) {
            if fade.is_idle() {
                continue;
            }
            let gain = fade.next();
            let frame = performance.next_frame();
            left += frame.left * gain;
            right += frame.right * gain;
            send += frame.send * gain;
        }
        let (wet_left, wet_right) = self.reverb.process(send);
        [
            limit(MASTER_GAIN * (left + wet_left)),
            limit(MASTER_GAIN * (right + wet_right)),
        ]
    }
}

fn limit(sample: f32) -> f32 {
    if !sample.is_finite() {
        return 0.0;
    }
    let magnitude = sample.abs();
    if magnitude <= KNEE {
        return sample;
    }
    let excess = (magnitude - KNEE) / (1.0 - KNEE);
    (KNEE + (1.0 - KNEE) * excess / (1.0 + excess)).copysign(sample)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn render(engine: &mut Engine, requested: Option<Theme>, seconds: f32) -> Vec<[f32; 2]> {
        let mut frames = vec![[0.0; 2]; (RATE * seconds) as usize];
        for block in frames.chunks_mut(512) {
            engine.render(requested, block);
        }
        frames
    }

    fn peak(frames: &[[f32; 2]]) -> f32 {
        frames
            .iter()
            .flatten()
            .fold(0.0f32, |peak, sample| peak.max(sample.abs()))
    }

    fn decibels(frames: &[[f32; 2]]) -> f32 {
        let power: f32 = frames.iter().flatten().map(|sample| sample * sample).sum();
        10.0 * (power / (2.0 * frames.len() as f32)).log10()
    }

    #[test]
    fn nothing_requested_means_pure_silence() {
        let mut engine = Engine::new(RATE, 1);
        let frames = render(&mut engine, None, 1.0);
        assert!(frames.iter().flatten().all(|sample| sample.abs() < 1.0e-9));
    }

    #[test]
    fn the_limiter_keeps_anything_inside_unit_range_and_ignores_garbage() {
        for sample in [0.5, 0.79, 0.81, 1.0, 3.0, 1.0e6, -3.0, -1.0e6] {
            let limited = limit(sample);
            assert!(limited.abs() <= 1.0, "{sample} became {limited}");
            assert_eq!(limited.signum(), sample.signum());
        }
        assert_eq!(limit(0.5), 0.5);
        assert_eq!(limit(f32::NAN), 0.0);
        assert_eq!(limit(f32::INFINITY), 0.0);
    }

    #[test]
    fn the_limiter_grows_without_ever_folding_back() {
        let outputs: Vec<f32> = (0..400).map(|step| limit(step as f32 * 0.02)).collect();
        assert!(outputs.windows(2).all(|pair| pair[1] >= pair[0]));
    }

    #[test]
    fn every_theme_plays_clean_comfortable_and_never_clips() {
        for theme in Theme::ALL {
            let mut engine = Engine::new(RATE, 7);
            let frames = render(&mut engine, Some(theme), 14.0);
            assert!(
                frames.iter().flatten().all(|sample| sample.is_finite()),
                "{theme:?}"
            );
            assert!(peak(&frames) < 1.0, "{theme:?} peak {}", peak(&frames));
            let loudness = decibels(&frames[(RATE * 5.0) as usize..]);
            assert!(
                (-30.0..-10.0).contains(&loudness),
                "{theme:?} loudness {loudness} dBFS"
            );
        }
    }

    #[test]
    fn changing_theme_crossfades_and_ends_on_the_new_one_alone() {
        let mut engine = Engine::new(RATE, 3);
        render(&mut engine, Some(Theme::Title), 4.0);
        let seconds_to_settle_and_fade = 1.0 + 2.5 + 0.5;
        let frames = render(&mut engine, Some(Theme::Day), seconds_to_settle_and_fade);
        assert!(engine.fades[Theme::Title.index()].is_idle());
        assert!(!engine.fades[Theme::Day.index()].is_idle());
        assert_eq!(engine.fades[Theme::Day.index()].next(), 1.0);
        assert!(
            frames
                .iter()
                .flatten()
                .all(|sample| sample.is_finite() && sample.abs() < 1.0)
        );
    }

    #[test]
    fn the_crossfade_is_no_more_abrupt_than_the_themes_themselves() {
        let steepest = |frames: &[[f32; 2]]| {
            frames
                .windows(2)
                .map(|pair| (pair[1][0] - pair[0][0]).abs())
                .fold(0.0f32, f32::max)
        };
        let alone = |theme: Theme| {
            let mut engine = Engine::new(RATE, 3);
            let frames = render(&mut engine, Some(theme), 14.0);
            steepest(&frames[(RATE * 4.0) as usize..])
        };
        let mut engine = Engine::new(RATE, 3);
        render(&mut engine, Some(Theme::Title), 6.0);
        let crossfade = render(&mut engine, Some(Theme::Night), 6.0);
        let limit = 1.3 * alone(Theme::Title).max(alone(Theme::Night));
        assert!(
            steepest(&crossfade) < limit,
            "steepest {} limit {limit}",
            steepest(&crossfade)
        );
    }

    #[test]
    fn a_short_spike_of_another_request_does_not_start_a_crossfade() {
        let mut engine = Engine::new(RATE, 3);
        render(&mut engine, Some(Theme::Day), 3.0);
        render(&mut engine, Some(Theme::Night), 0.5);
        render(&mut engine, Some(Theme::Day), 2.0);
        assert!(engine.fades[Theme::Night.index()].is_idle());
    }

    #[test]
    fn the_same_seed_renders_the_same_music() {
        let first = render(&mut Engine::new(RATE, 11), Some(Theme::Night), 3.0);
        let second = render(&mut Engine::new(RATE, 11), Some(Theme::Night), 3.0);
        assert_eq!(first, second);
    }
}
