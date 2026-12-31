//! Makes the numbers that the canvas shows for the bars beside what plays (T2911): sound made here
//! (drums, bass, a melody, a quiet part, something like speech, silence), read by this module's own
//! code as the recording tool hands it over. No sound is played and none is anyone's recording.
//!
//!     LEVELS_FIXTURE=FILE cargo test -p kit-system --lib levels -- --ignored --nocapture
use std::fmt::Write;

use super::{HOP, Meter, RATE, Signal, TUNING, Tuning};

/// Samples in one write of the tool's.
const LUMP: usize = 2048;
/// The parts, each with its length in seconds.
const PARTS: [(&str, f32); 5] = [("Drums, bass and melody", 10.0), ("A quiet part", 5.0), ("Speech-like", 5.0), ("Silence", 2.0), ("Drums and bass", 4.0)];

/// White noise, the same every time.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

fn sine(hz: f32, t: f32) -> f32 {
    (std::f32::consts::TAU * hz * t).sin()
}

/// Kick on each beat, snare on the second and fourth, hats between, at 112 a minute.
fn drums(t: f32, noise: &mut Noise, before: &mut f32) -> f32 {
    let beat = 60.0 / 112.0;
    let in_beat = t % beat;
    let count = (t / beat) as usize % 4;
    let white = noise.next();
    let high = (white - *before) * 0.5;
    *before = white;
    let kick = sine(52.0 + 60.0 * (-in_beat * 40.0).exp(), in_beat) * (-in_beat * 14.0).exp() * 0.6;
    let snare = if count % 2 == 1 { white * (-in_beat * 18.0).exp() * 0.3 } else { 0.0 };
    let hat = high * (-((t + beat / 2.0) % beat) * 45.0).exp() * 0.25;
    kick + snare + hat
}

fn bass(t: f32) -> f32 {
    const NOTES: [f32; 8] = [55.0, 55.0, 82.4, 73.4, 65.4, 65.4, 98.0, 82.4];
    let step = 60.0 / 112.0 / 2.0;
    let hz = NOTES[(t / step / 2.0) as usize % NOTES.len()];
    (sine(hz, t) + 0.4 * sine(hz * 2.0, t)) * (-(t % step) * 5.0).exp() * 0.25
}

fn melody(t: f32) -> f32 {
    const NOTES: [f32; 12] = [440.0, 523.3, 659.3, 587.3, 523.3, 784.0, 659.3, 880.0, 784.0, 659.3, 587.3, 523.3];
    let step = 60.0 / 112.0 * 0.75;
    let hz = NOTES[(t / step) as usize % NOTES.len()];
    let in_step = t % step;
    let envelope = (in_step * 60.0).min(1.0) * (-in_step * 3.0).exp();
    (sine(hz, t) + 0.5 * sine(hz * 2.0, t) + 0.3 * sine(hz * 3.0, t) + 0.15 * sine(hz * 6.0, t)) * envelope * 0.14
}

/// Syllables of a voiced buzz through two moving formants, with a hiss before some, and pauses.
fn speech(t: f32, noise: &mut Noise) -> f32 {
    let syllable = 0.21;
    let n = (t / syllable) as usize;
    let in_syllable = t % syllable / syllable;
    // Words of a few syllables, then a breath.
    if n % 9 == 7 || n % 9 == 8 {
        return 0.0;
    }
    let envelope = (std::f32::consts::PI * in_syllable).sin().powi(2) * (0.6 + 0.4 * ((n * 7 % 5) as f32 / 4.0));
    let first = 350.0 + 130.0 * (n * 3 % 4) as f32;
    let second = 1100.0 + 300.0 * (n * 5 % 4) as f32;
    let pitch = 120.0 + 15.0 * sine(0.7, t);
    let voice: f32 = (1..28)
        .map(|k| {
            let hz = pitch * k as f32;
            let gain = (-((hz - first) / 180.0).powi(2)).exp() + 0.5 * (-((hz - second) / 260.0).powi(2)).exp();
            gain * sine(hz, t)
        })
        .sum();
    let hiss = if n % 4 == 2 && in_syllable < 0.3 { noise.next() * 0.25 } else { 0.0 };
    (voice * 0.16 + hiss) * envelope
}

/// The whole piece, and where each part begins in milliseconds.
fn music() -> (Vec<f32>, Vec<(u32, &'static str)>) {
    let (mut noise, mut before) = (Noise(0x2911), 0.0);
    let (mut samples, mut parts) = (Vec::new(), Vec::new());
    for (name, seconds) in PARTS {
        parts.push((samples.len() as u32 / (RATE as u32 / 1000), name));
        for i in 0..(seconds * RATE as f32) as usize {
            let t = i as f32 / RATE as f32;
            samples.push(match name {
                "Drums, bass and melody" => drums(t, &mut noise, &mut before) + bass(t) + melody(t),
                "A quiet part" => melody(t) * 0.12 + bass(t) * 0.05,
                "Speech-like" => speech(t, &mut noise),
                "Silence" => 0.0,
                _ => drums(t, &mut noise, &mut before) + bass(t),
            });
        }
    }
    (samples, parts)
}

/// The lines the helper would write for four bars, each with its time in milliseconds.
fn lines(samples: &[f32], tuning: Tuning) -> Vec<(u32, Vec<f32>)> {
    let mut signal = Signal::default();
    let mut meter = Meter::new(4, tuning);
    let mut got: Vec<(u32, Vec<f32>)> = vec![(0, vec![0.0; 4])];
    for (i, lump) in samples.chunks(LUMP).enumerate() {
        signal.feed(&lump.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>());
        if signal.fresh < HOP {
            continue;
        }
        let (power, seconds) = signal.read();
        if meter.take(&power, seconds) {
            let line: Vec<f32> = meter.line.iter().map(|&v| (v * 100.0).round() / 100.0).collect();
            if got.last().is_some_and(|(_, last)| *last != line) {
                got.push((((i + 1) * LUMP * 1000 / RATE) as u32, line));
            }
        }
    }
    got
}

#[test]
#[ignore = "writes the canvas's fixture"]
fn write_canvas_levels() {
    let (samples, parts) = music();
    let length = samples.len() / (RATE / 1000);
    let mut out = String::from(
        "// Made by desktop/system/helper/src/levels_fixture.rs from sound that it makes itself: what the\n\
         // helper writes for four bars, each line with its time in milliseconds (T2911). Not by hand.\n",
    );
    writeln!(out, "export const LENGTH = {length};\n").unwrap();
    writeln!(out, "export const PARTS: readonly (readonly [at: number, name: string])[] = [").unwrap();
    for (at, name) in &parts {
        writeln!(out, "  [{at}, \"{name}\"],").unwrap();
    }
    writeln!(out, "];\n").unwrap();
    writeln!(out, "export type Lines = readonly (readonly [at: number, bands: readonly number[]])[];").unwrap();
    for (name, tuning) in [
        // As on main before T2911: a line for every reading.
        ("TODAY", Tuning { range_db: 30.0, readings_a_line: 1, at_once: 1.0 }),
        ("CALM", TUNING),
        ("CALMER", Tuning { range_db: 44.0, readings_a_line: 2, at_once: 0.3 }),
    ] {
        let got = lines(&samples, tuning);
        writeln!(out, "\nexport const {name}: Lines = [").unwrap();
        for (at, bands) in &got {
            writeln!(out, "  [{at}, {bands:?}],").unwrap();
        }
        writeln!(out, "];").unwrap();
        // How much it moves: points of height (11 from nothing to full) changed, a bar a second.
        let moved: f32 = got.windows(2).map(|w| w[0].1.iter().zip(&w[1].1).map(|(a, b)| (a - b).abs()).sum::<f32>()).sum();
        let seconds = length as f32 / 1000.0;
        println!("{name}: {:.1} lines a second, {:.0} points a bar a second", got.len() as f32 / seconds, moved * 11.0 / 4.0 / seconds);
    }
    std::fs::write(std::env::var("LEVELS_FIXTURE").expect("LEVELS_FIXTURE"), out).unwrap();
}
