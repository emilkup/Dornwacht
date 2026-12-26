//! One-shot instruments synthesized at startup and cached for the entire game.
use macroquad::audio::{Sound, load_sound_from_bytes, play_sound_once};
use std::{cell::Cell, f32::consts::TAU};

#[derive(Clone, Copy, Debug)]
pub enum Cue {
    Build,
    Wave,
    Victory,
    Defeat,
    Leak,
    Clear,
    Meteor,
    Arrow,
    Cannon,
    Ice,
    Spark,
    Flight,
    Select,
}

use Cue::*;
const CUES: &[Cue] = &[
    Build, Wave, Victory, Defeat, Leak, Clear, Meteor, Arrow, Cannon, Ice, Spark, Flight, Select,
];

struct Bank {
    clips: Vec<Sound>,
    next: Cell<usize>,
}
pub struct Sounds(Vec<Bank>);
impl Sounds {
    pub async fn new() -> Self {
        let mut banks = vec![];
        for &cue in CUES {
            let mut clips = vec![];
            for &pitch in cue.pitches() {
                let bytes = wav(&cue.render(pitch).0, 1);
                clips.push(load_sound_from_bytes(&bytes).await.expect("PCM effect"));
            }
            banks.push(Bank {
                clips,
                next: Cell::new(0),
            });
        }
        Self(banks)
    }
    pub fn play(&self, cue: Cue) {
        let bank = &self.0[cue as usize];
        let index = bank.next.get();
        play_sound_once(&bank.clips[index]);
        bank.next.set((index + 1) % bank.clips.len());
    }
}

impl Cue {
    // Repeated strikes rotate through slightly different pitches.
    fn pitches(self) -> &'static [f32] {
        match self {
            Arrow | Cannon | Spark => &[1., 0.944, 1.059],
            Ice | Build => &[1., 0.8, 4. / 3.],
            _ => &[1.],
        }
    }

    fn render(self, pitch: f32) -> Clip {
        let mut s = Clip::default();
        match self {
            Select => {
                s.knock(0, 52, 587.33, 0.059);
                s.chime(9, 76, 880., 0.027);
            }
            Build => {
                s.knock(0, 115, 149. * pitch, 0.14);
                s.noise(0, 69, 0.46, 0.18);
                s.knock(86, 124, 198. * pitch, 0.11);
                s.chime(88, 339, 880. * pitch, 0.071);
            }
            Wave => {
                s.knock(0, 275, 84., 0.134);
                s.knock(161, 392, 69., 0.138);
                s.horn(15, 265, 220., 0.083);
                s.horn(177, 460, 293.66, 0.091);
            }
            Victory => {
                for (i, hz) in [293.66, 349.23, 440., 587.33, 880.].into_iter().enumerate() {
                    let at = i * 119;
                    s.horn(at, 560, hz * 0.5, 0.072);
                    s.chime(at, 754, hz, 0.083);
                }
                s.knock(476, 460, 73., 0.116);
            }
            Defeat => {
                for (i, hz) in [293.66, 261.63, 220., 146.83].into_iter().enumerate() {
                    s.horn(i * 181, 760, hz, 0.091);
                    s.chime(i * 181, 562, hz * 2., 0.047);
                }
                s.knock(543, 600, 73., 0.12);
            }
            Leak => {
                s.knock(0, 189, 104., 0.116);
                s.horn(0, 188, 220., 0.115);
                s.horn(98, 234, 155.56, 0.082);
            }
            Clear => {
                for (i, hz) in [440., 587.33, 880.].into_iter().enumerate() {
                    s.chime(i * 95, 486, hz, 0.094);
                }
            }
            Meteor => {
                // Strike at 190 ms, just as the fireball lands.
                s.wind(0, 206, 0.36, 0.16);
                s.layer(0, 200, |t, u| {
                    let whistle = TAU * t * (1120. - 438. * u);
                    0.034 * whistle.sin() * (u * 2.).min(1.)
                });
                s.knock(190, 810, 59., 0.192);
                s.knock(196, 487, 108., 0.094);
                s.noise(190, 219, 0.72, 0.16);
                s.noise(194, 806, 0.10, 0.46);
                for i in [294, 335, 434, 526, 668] {
                    s.noise(i, 69, 0.54, 29. / i as f32);
                }
            }
            Flight => {
                // Wingbeats under a rising trail of ice crystals.
                for (i, gain) in [0.39, 0.32, 0.23].into_iter().enumerate() {
                    let at = i * 276;
                    s.wind(at, 398, 0.084, gain);
                    s.wind(at + 46, 255, 0.42, gain * 0.15);
                    s.knock(at + 96, 296, 103., gain * 0.192);
                }
                for (i, hz) in [587.33, 880., 1174.66, 1396.91, 1760.]
                    .into_iter()
                    .enumerate()
                {
                    s.chime(i * 73 + 60, 646, hz, 0.052 - i as f32 * 0.006);
                }
            }
            Arrow => {
                s.layer(0, 46, |t, u| {
                    0.038 * (TAU * pitch * t * (1270. - 445. * u)).sin() * u
                });
                s.noise(34, 57, 0.65, 0.14);
                s.knock(34, 121, 206. * pitch, 0.105);
            }
            Cannon => {
                s.noise(0, 86, 0.54, 0.15);
                s.noise(5, 252, 0.15, 0.22);
                s.knock(0, 296, 84. * pitch, 0.123);
            }
            Ice => {
                s.noise(0, 90, 0.8, 0.115);
                s.chime(0, 263, 880. * pitch, 0.058);
                s.chime(19, 144, 1517. * pitch, 0.038);
                s.chime(56, 182, 1174.66 * pitch, 0.036);
            }
            Spark => {
                for (at, hz) in [(0, 933.), (36, 670.), (77, 446.)] {
                    s.layer(at, 77, |t, u| {
                        let phase = TAU * hz * pitch * t * (1. - 0.38 * u);
                        0.070 * (phase + (2.47 * phase).sin()).sin() * (-4.2 * u).exp()
                    });
                    s.noise(at, 45, 0.76, 0.098);
                }
            }
        }
        s
    }
}

#[derive(Default)]
struct Clip(Vec<f32>);

impl Clip {
    // Durations are in milliseconds. Each layer has a 1 ms attack and
    // a short release to keep the wave boundaries free of clicks.
    fn layer(&mut self, at: usize, duration: usize, mut voice: impl FnMut(f32, f32) -> f32) {
        let start = at * 441 / 10;
        let n = duration * 441 / 10;
        if self.0.len() < start + n {
            self.0.resize(start + n, 0.);
        }
        for (i, dest) in self.0[start..start + n].iter_mut().enumerate() {
            let t = i as f32 / 44100.;
            let u = i as f32 / (n - 1) as f32;
            *dest += voice(t, u) * (t * 1000.).min(1.) * ((1. - u) * 9.).min(1.);
        }
    }

    fn knock(&mut self, at: usize, ms: usize, hz: f32, gain: f32) {
        self.layer(at, ms, |t, u| {
            let phase = TAU * hz * (t + 0.018 * (1. - (-92. * t).exp()));
            let wood = (phase * 2.73).sin() + 0.53 * (phase * 4.12).sin();
            gain * (phase.sin() + 0.43 * wood * (-16. * u).exp()) * (-5. * u).exp()
        });
    }

    fn chime(&mut self, at: usize, ms: usize, hz: f32, gain: f32) {
        self.layer(at, ms, |t, u| {
            let p = TAU * hz * t;
            let ring = (p * 2.011).sin() + 0.45 * (p * 3.74).sin();
            gain * (p.sin() + 0.32 * ring * (-8. * u).exp()) * (-5. * u).exp()
        });
    }

    fn horn(&mut self, at: usize, ms: usize, hz: f32, gain: f32) {
        self.layer(at, ms, |t, u| {
            let p = TAU * hz * t + 0.05 * (TAU * 5. * t).sin();
            let tone = p.sin() + 0.4 * (p * 2.006).sin() + 0.15 * (p * 3.).sin();
            gain * tone * (t * 54.).min(1.) * (1. - u).powi(2)
        });
    }

    fn noise(&mut self, at: usize, ms: usize, brightness: f32, gain: f32) {
        let mut filter = filtered_noise(at, brightness);
        self.layer(at, ms, |_, u| gain * filter() * (-5. * u).exp());
    }

    fn wind(&mut self, at: usize, ms: usize, brightness: f32, gain: f32) {
        let mut filter = filtered_noise(at, brightness);
        self.layer(at, ms, |_, u| {
            gain * filter() * (u * TAU * 0.5).sin().powi(2)
        });
    }
}

// One-pole filter for both low rumbles and sharp crackles.
fn filtered_noise(at: usize, brightness: f32) -> impl FnMut() -> f32 {
    let mut state = at as u32 + 7;
    let mut low = 0.;
    move || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        low += brightness * (state as f32 / u32::MAX as f32 * 2. - 1. - low);
        low
    }
}

/// Interleaved 44.1 kHz samples, normalized to the range -1..1.
pub(crate) fn wav(samples: &[f32], channels: u16) -> Vec<u8> {
    let size = (samples.len() * 2) as u32;
    let frame_bytes = 2 * channels;
    let mut data = Vec::with_capacity(44 + size as usize);
    data.extend(b"RIFF");
    data.extend((36 + size).to_le_bytes());
    data.extend(b"WAVEfmt ");
    data.extend(16u32.to_le_bytes());
    data.extend(1u16.to_le_bytes());
    data.extend(channels.to_le_bytes());
    data.extend(44100u32.to_le_bytes());
    data.extend((44100 * frame_bytes as u32).to_le_bytes());
    data.extend(frame_bytes.to_le_bytes());
    data.extend(16u16.to_le_bytes());
    data.extend(b"data");
    data.extend(size.to_le_bytes());
    for &s in samples {
        data.extend(((s * i16::MAX as f32) as i16).to_le_bytes());
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effects_have_silent_edges_and_mixing_headroom() {
        for (index, &cue) in CUES.iter().enumerate() {
            assert_eq!(cue as usize, index);
            for &pitch in cue.pitches() {
                let samples = cue.render(pitch).0;
                assert_eq!(samples.first(), Some(&0.));
                assert_eq!(samples.last(), Some(&0.));
                assert!(samples.iter().all(|s| s.abs() < 0.5), "{cue:?}");
                assert!(samples.iter().any(|s| s.abs() > 0.01), "{cue:?}");
            }
        }
    }

    #[test]
    fn stereo_header_matches_the_interleaved_payload() {
        let bytes = wav(&[0., 0.5, -0.5, 0.], 2);
        assert_eq!(&bytes[22..24], &2u16.to_le_bytes());
        assert_eq!(&bytes[28..32], &176400u32.to_le_bytes());
        assert_eq!(&bytes[32..34], &4u16.to_le_bytes());
        assert_eq!(&bytes[40..44], &8u32.to_le_bytes());
        assert_eq!(bytes.len(), 52);
    }
}
