//! Original score. Both loops start on the same downbeat and run at wall-clock
//! speed. A wave brings in the rhythm section without restarting the melody.
use crate::sound::wav;
use macroquad::{
    audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound, set_sound_volume},
    experimental::coroutines::{Coroutine, start_coroutine},
    window::next_frame,
};
use std::f32::consts::TAU;

pub struct Music {
    current: Option<Track>,
    fading: Option<Track>,
    loading: Option<Coroutine<Track>>,
}

struct Track {
    scene: usize,
    theme: Sound,
    rhythm: Sound,
    volume: f32,
    intensity: f32,
}

impl Track {
    async fn prepare(scene: usize) -> Self {
        // Only synthesize the requested map. Keep DSP off the game's thread
        // and hand the finished PCM to macroquad on the main thread.
        let worker = std::thread::spawn(move || {
            let (theme, rhythm) = render(&SCORES[scene]);
            (wav(&theme, 1), wav(&rhythm, 1))
        });
        while !worker.is_finished() {
            next_frame().await;
        }
        let (theme, rhythm) = worker.join().expect("score synthesis");
        let theme = load_sound_from_bytes(&theme).await.expect("theme");
        next_frame().await;
        let rhythm = load_sound_from_bytes(&rhythm).await.expect("rhythm");
        Self {
            scene,
            theme,
            rhythm,
            volume: 0.,
            intensity: 0.,
        }
    }

    fn start(&self) {
        for sound in [&self.theme, &self.rhythm] {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: true,
                    volume: 0.,
                },
            );
        }
    }

    fn mix(&mut self, enabled: bool, active: bool, battle: bool, dt: f32) {
        let volume = if !enabled {
            0.
        } else if active {
            (self.volume + dt * 1.8).min(1.)
        } else {
            (self.volume - dt * 2.2).max(0.)
        };
        let intensity = (self.intensity + dt * if battle { 2.6 } else { -1.5 }).clamp(0., 1.);
        if volume != self.volume {
            set_sound_volume(&self.theme, volume);
        }
        if intensity * volume != self.intensity * self.volume {
            set_sound_volume(&self.rhythm, intensity * volume);
        }
        self.volume = volume;
        self.intensity = intensity;
    }
}

impl Music {
    pub async fn new() -> Self {
        Self {
            current: None,
            fading: None,
            loading: None,
        }
    }

    pub fn update(&mut self, scene: Option<usize>, battle: bool, enabled: bool, dt: f32) {
        let scene = scene.map_or(0, |i| i + 1);
        if let Some(loader) = &self.loading
            && let Some(track) = loader.retrieve()
        {
            self.loading = None;
            if track.scene == scene && enabled {
                track.start();
                self.fading = self.current.replace(track);
            }
        }
        if enabled
            && self.loading.is_none()
            && self.current.as_ref().is_none_or(|t| t.scene != scene)
        {
            self.loading = Some(start_coroutine(Track::prepare(scene)));
        }
        if let Some(track) = &mut self.current {
            track.mix(enabled, track.scene == scene, battle, dt);
        }
        if let Some(old) = &mut self.fading {
            old.mix(enabled, false, false, dt);
            if old.volume <= 0. {
                self.fading = None;
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Voice {
    Strings,
    Horn,
    Flute,
    Harp,
    Bell,
    Reed,
}
use Voice::*;

struct Score {
    tonic: i32,
    scale: [i32; 7],
    eighth: usize,
    voice: Voice,
    chords: &'static [u8; 16],
    tune: [&'static str; 16],
    harp: &'static [u8],
    drums: &'static [u8],
}
const MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];
const DORIAN: [i32; 7] = [0, 2, 3, 5, 7, 9, 10];
const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

// One digit per eighth note. Dashes hold, dots rest. The two shorter
// patterns accompany each bar with arpeggios and frame-drum accents.
const SCORES: [Score; 7] = [
    Score {
        // Dornwacht, D dorian. The horn call returns at the moon keep.
        tonic: 62,
        scale: DORIAN,
        eighth: 12_288,
        voice: Horn,
        chords: b"1743174517434711",
        tune: [
            "1--5-4", "2--.12", "4-65-4", "3--...", "1-35-8", "7--5-4", "6-54-3", "2---.5",
            "8--9-8", "7--.57", "6-54-6", "5--.32", "4-6-54", "2-47-2", "3--2-1", "1--...",
        ],
        harp: b"142536",
        drums: b"K..T.s",
    },
    Score {
        // Waldpass, six-eight, a flute answers a plucked folk dance.
        tonic: 67,
        scale: MAJOR,
        eighth: 10_240,
        voice: Flute,
        chords: b"1451642514516451",
        tune: [
            "3-21.3", "4-65-4", "2-.127", "5--...", "6-53-1", "4--6-4", "2-42-1", "2--.12",
            "3-25-3", "6--.54", "5-78-9", "8--5-3", "6-35-3", "4-32-1", "2-57-2", "1---..",
        ],
        harp: b"143253",
        drums: b"K.sT.s",
    },
    Score {
        // Goldhain, a waltz for harp and strings.
        tonic: 65,
        scale: MAJOR,
        eighth: 13_312,
        voice: Harp,
        chords: b"1634265143512645",
        tune: [
            "5-3-21", "3-6-.5", "7-53-2", "4---..", "2-4-62", "3-5-86", "7-5-42", "3---.5",
            "8-6-54", "7-5-32", "2-5-79", "8---..", "9-6-42", "3-6-83", "4-68-6", "5---.2",
        ],
        harp: b"1.4.3.",
        drums: b"K.s.sT",
    },
    Score {
        // Frostklamm, high celesta, long gaps between the echoes.
        tonic: 62,
        scale: MINOR,
        eighth: 16_384,
        voice: Bell,
        chords: b"1637467516734621",
        tune: [
            "8---..53", "6--.3-1-", "5---..32", "2---....", "4---.67-", "8---..35", "7--5.42-",
            "2---....", "8---.9-8", "6--3.5-6", "7--.2-4-", "5---....", "6--.4-1-", "3---..12",
            "4---.32-", "1---....",
        ],
        harp: b"1..4.2..",
        drums: b"K..sT.s.",
    },
    Score {
        // Nebelmoor, five-four grouped in three then two.
        tonic: 55,
        scale: DORIAN,
        eighth: 11_264,
        voice: Reed,
        chords: b"1147371514173471",
        tune: [
            "1---.3-2-1",
            "5---..3---",
            "4--6--8-6-",
            "7---......",
            "5--3-2.1-3",
            "2---..4-7-",
            "8--5--3---",
            "2---......",
            "8---.5-4-3",
            "6---..4---",
            "5--8--9-8-",
            "7---......",
            "5--3-2.3-5",
            "6---..4-1-",
            "2---.4-2--",
            "1-----....",
        ],
        harp: b"1..3..2.4.",
        drums: b"K..Ts.K.s.",
    },
    Score {
        // Glutgrat, low brass, Phrygian second and 3+3+2 accents.
        tonic: 57,
        scale: [0, 1, 3, 5, 7, 8, 10],
        eighth: 9_216,
        voice: Horn,
        chords: b"1121462113214671",
        tune: [
            "1--1-351", "5--4-3..", "2--4-6-4", "3--1-...", "4--4-168", "6--3-1..", "2--6-742",
            "1---....", "8--8-5-8", "7--5-3..", "6--9-6-4", "5--3-...", "4--6-8-4", "3--6-8..",
            "7--4-2--", "1---..51",
        ],
        harp: b"13.14.32",
        drums: b"K.sK.sT.",
    },
    Score {
        // Mondfeste, silver reed over a broken bass ostinato.
        tonic: 62,
        scale: MINOR,
        eighth: 11_264,
        voice: Reed,
        chords: b"1743167517434671",
        tune: [
            "1--.5-43", "2---..12", "4-6-5--4", "3---..53", "1--3.5-8", "6---5-36", "7-54.2-4",
            "5---...5", "8--.9-85", "7---..57", "6-5-4--6", "5---..32", "4--6.5-4", "3---1-36",
            "7-42.3-2", "1---....",
        ],
        harp: b"14253426",
        drums: b"K.ssT.Ks",
    },
];

const RATE: f32 = 44_100.;
fn hz(midi: i32) -> f32 {
    440. * 2f32.powf((midi - 69) as f32 / 12.)
}

fn render(score: &Score) -> (Vec<f32>, Vec<f32>) {
    let pitch = |degree: usize| score.tonic + score.scale[degree % 7] + (degree / 7) as i32 * 12;
    let step = score.eighth;
    let bar = score.harp.len() * step;
    let mut music = vec![0.; bar * 16];
    let mut rhythm = vec![0.; bar * 4];
    for (n, line) in score.tune.iter().enumerate() {
        let start = n * bar;
        let root = (score.chords[n] - b'1') as usize;
        let bass = 36 + pitch(root) % 12;
        let chord = |i| bass + pitch(root + i) - pitch(root);
        note(&mut music, start, bar, bass, Strings, 0.81);
        for degree in [2, 4] {
            note(&mut music, start, bar, chord(degree) + 12, Strings, 0.30);
        }
        let melody = line.as_bytes();
        for (i, &digit) in melody.iter().enumerate() {
            let at = start + i * step;
            if digit.is_ascii_digit() {
                let held = melody[i + 1..].iter().take_while(|&&d| d == b'-').count();
                let midi = pitch((digit - b'1') as usize);
                let level = if i == 0 { 1. } else { 0.82 };
                note(&mut music, at, (1 + held) * step, midi, score.voice, level);
                // The second statement has a quiet, high doubling voice.
                if (8..14).contains(&n) && held > 0 {
                    note(&mut music, at, step, midi + 12, Bell, 0.22);
                }
            }
            if let d @ b'1'..=b'6' = score.harp[i] {
                let offset = [0, 2, 4, 7, 9, 11][(d - b'1') as usize];
                let level = if i == 0 { 0.52 } else { 0.34 };
                note(&mut music, at, step, chord(offset) + 12, Harp, level);
            }
            if n < 4 {
                let accent = score.drums[i];
                let fill = n == 3 && i + 1 == melody.len();
                drum(&mut rhythm, at, accent, fill, hz(score.tonic - 24));
            }
        }
    }
    finish(&mut music, 0.015);
    finish(&mut rhythm, 0.012);
    (music, rhythm)
}

// Additive, slightly detuned voices. Note tails wrap across the loop point.
fn note(mix: &mut [f32], at: usize, duration: usize, midi: i32, voice: Voice, level: f32) {
    let freq = hz(midi);
    let (attack, release) = match voice {
        Strings => (0.25, 0.44),
        Flute => (0.047, 0.15),
        Horn => (0.072, 0.19),
        Reed => (0.036, 0.12),
        Harp => (0.004, 0.94),
        Bell => (0.008, 1.65),
    };
    let length = duration as f32 / RATE + release;
    for i in 0..(length * RATE) as usize {
        let t = i as f32 / RATE;
        let a = TAU * freq * t;
        let rise = (t / attack).min(1.);
        let fall = ((length - t) / release).min(1.);
        let x = match voice {
            Strings => {
                let pair = (a * 0.997).sin() + (a * 1.003).sin();
                0.43 * pair + 0.29 * (a * 2.002).sin() + 0.12 * (a * 3.01).sin()
            }
            Harp => {
                let pluck =
                    (a * 2.001).sin() * 0.49 + (a * 3.007).sin() * 0.26 + (a * 5.01).sin() * 0.13;
                (a.sin() + pluck * (-5. * t).exp()) * (-3.9 * t).exp()
            }
            Bell => {
                let overtone = (a * 3.008).sin() * 0.36 + (a * 4.11).sin() * 0.15;
                (a.sin() + overtone * (-4. * t).exp()) * (-2.3 * t).exp()
            }
            Horn | Reed | Flute => {
                let v = a + 0.21 * (32. * t).sin() * (t * 3.).min(1.);
                match voice {
                    Horn => {
                        0.76 * v.sin()
                            + 0.41 * (2. * v).sin()
                            + 0.19 * (3. * v).sin()
                            + 0.09 * (4. * v).sin()
                    }
                    Reed => {
                        0.82 * v.sin()
                            + 0.22 * (3. * v).sin()
                            + 0.09 * (5. * v).sin()
                            + 0.07 * (2. * v).sin()
                    }
                    _ => 0.84 * v.sin() + 0.16 * (v * 2.).sin() + 0.07 * (v * 3.01).sin(),
                }
            }
        };
        mix[(at + i) % mix.len()] += x * level * rise * fall * fall;
    }
}

fn drum(mix: &mut [f32], at: usize, accent: u8, fill: bool, root: f32) {
    let (pitch, gain) = match accent {
        _ if fill => (root * 2., 0.48),
        b'K' => (root, 1.),
        b'T' => (root * 1.5, 0.64),
        b's' => (0., 0.25),
        _ => return,
    };
    let mut seed = at as u32;
    let mut prev = 0.;
    for i in 0..22_050 {
        let t = i as f32 / RATE;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = seed as f32 / u32::MAX as f32 - 0.5;
        let phase = TAU * pitch * (t + 0.009 * (1. - (-60. * t).exp()));
        let body = (phase.sin() + 0.34 * (phase * 1.52).sin()) * (-13. * t).exp();
        let skin = if pitch == 0. {
            noise - prev
        } else {
            noise * 0.43
        };
        prev = noise;
        mix[(at + i) % mix.len()] += gain * (t * 380.).min(1.) * (body + skin * (-42. * t).exp());
    }
}

fn finish(mix: &mut [f32], rms: f32) {
    // Uneven early reflections and a soft, diffuse tail. Circular delays
    // preserve ambience through the end of each phrase.
    let mut tap = vec![0.; mix.len()];
    for (delay, level) in [
        (1763, 0.11),
        (2741, 0.13),
        (4909, 0.12),
        (8623, 0.17),
        (13931, 0.10),
    ] {
        let (before, tail) = mix.split_at(mix.len() - delay);
        tap[..delay].copy_from_slice(tail);
        tap[delay..].copy_from_slice(before);
        for (out, echo) in mix.iter_mut().zip(&tap) {
            *out += level * echo;
        }
    }
    let power = mix.iter().map(|x| x * x).sum::<f32>() / mix.len() as f32;
    let gain = rms / power.sqrt();
    for x in mix {
        *x *= gain;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn score_meters_and_loop_alignment() {
        for score in &SCORES {
            assert!(score.tune.iter().all(|line| line.len() == score.harp.len()));
            assert_eq!(score.drums.len(), score.harp.len());
            assert_eq!((score.harp.len() * score.eighth * 4) % 4096, 0);
        }
    }

    #[test]
    fn score_stems_have_headroom() {
        for score in &SCORES {
            let (theme, drums) = render(score);
            assert_eq!(theme.len(), drums.len() * 4);
            for samples in [&theme, &drums] {
                assert!(samples.iter().all(|v| v.abs() < 0.20));
                assert!(samples.iter().any(|v| v.abs() > 0.03));
                assert!((samples[0] - samples.last().unwrap()).abs() < 0.002);
            }
        }
    }
}
