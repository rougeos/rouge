//! What a player sent for a film, kept as bytes: for the tests and the fuzz targets. A recording
//! of a film holds pieces of it, so none is kept in the repository (README.md).
#![forbid(unsafe_code)]

use crate::formats::{Abilities, Ability, Fault, Film, Format, References, Refusal, Request, Sent, Slice};

#[derive(Clone, Debug)]
pub struct Recording {
    pub film: Film,
    /// The surface each picture is decoded to, and what came with it.
    pub pictures: Vec<(u32, Sent)>,
}

/// Stands for "no matrix" where a length is written.
const NONE: u32 = u32::MAX;

impl Recording {
    /// `None` if the bytes end early. All numbers have 32 bits, lowest byte first: the film's
    /// profile, width, height and depth; then for each picture its surface, its parameters, its
    /// matrix, the number of slices, and each slice's parameters and data. Each run of bytes
    /// comes after its length.
    pub fn read(mut from: &[u8]) -> Option<Recording> {
        let from = &mut from;
        let film = Film {
            profile: number(from)? as i32,
            width: number(from)?,
            height: number(from)?,
            depth: number(from)? as u8,
        };
        let mut pictures = Vec::new();
        while !from.is_empty() {
            let surface = number(from)?;
            let picture = run(from)??;
            let matrix = run(from)?;
            let mut slices = Vec::new();
            for _ in 0..number(from)? {
                slices.push(Slice {
                    parameters: run(from)??,
                    data: run(from)??.into(),
                });
            }
            pictures.push((
                surface,
                Sent {
                    picture,
                    matrix,
                    slices,
                },
            ));
        }
        Some(Recording { film, pictures })
    }

    /// Hands the whole film to a format, as the driver does.
    pub fn play(
        &self,
        format: &mut dyn Format,
        decoder: &Abilities,
    ) -> Result<Vec<Result<Vec<Request>, Fault>>, Refusal> {
        self.film.check()?;
        format.start(decoder, &self.film)?;
        let mut decoded = std::collections::BTreeMap::new();
        let mut time = 0;
        Ok(self
            .pictures
            .iter()
            .map(|(surface, sent)| {
                let requests = format.picture(sent, &References::new(decoded.clone()));
                time += 1000;
                // As the driver has it: after an error the surface's older picture is not found either.
                match requests {
                    Ok(_) => decoded.insert(*surface, time),
                    Err(_) => decoded.remove(surface),
                };
                requests
            })
            .collect())
    }
}

/// A decoder that takes whole pictures of up to a MiB and offers these controls, each with room for
/// `entries`.
pub fn decoder(controls: &[u32], entries: u32) -> Abilities {
    let ability = Ability {
        minimum: 0,
        maximum: 1,
        choices: vec![0, 1],
        entries,
    };
    Abilities {
        controls: controls.iter().map(|it| (*it, ability.clone())).collect(),
        room: 1 << 20,
    }
}

/// The bytes that `Recording::read` takes for a film's beginning.
pub fn write_film(film: &Film) -> Vec<u8> {
    [film.profile as u32, film.width, film.height, film.depth as u32]
        .iter()
        .flat_map(|it| it.to_le_bytes())
        .collect()
}

/// A new file for a film, with its beginning written, in the folder that `VIDEO_TRANSLATOR_RECORD`
/// names.
#[cfg(feature = "record")]
pub fn recorder(film: &Film) -> Option<std::fs::File> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU32, Ordering};
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let number = COUNT.fetch_add(1, Ordering::Relaxed);
    let folder = std::path::PathBuf::from(std::env::var_os("VIDEO_TRANSLATOR_RECORD")?);
    let mut file = std::fs::File::create(folder.join(format!("{}-{number}", std::process::id()))).ok()?;
    file.write_all(&write_film(film)).ok()?;
    Some(file)
}

/// The bytes for one picture after it.
pub fn write_picture(surface: u32, sent: &Sent) -> Vec<u8> {
    let mut out = surface.to_le_bytes().to_vec();
    let mut run = |bytes: Option<&[u8]>| {
        out.extend(bytes.map_or(NONE, |it| it.len() as u32).to_le_bytes());
        out.extend(bytes.unwrap_or_default());
    };
    run(Some(&sent.picture));
    run(sent.matrix.as_deref());
    let mut slices = (sent.slices.len() as u32).to_le_bytes().to_vec();
    for bytes in sent.slices.iter().flat_map(|it| [&it.parameters[..], &it.data]) {
        slices.extend((bytes.len() as u32).to_le_bytes());
        slices.extend(bytes);
    }
    out.extend(slices);
    out
}

/// A recording with single bytes changed: three bytes of `by` for each, its place and what to turn
/// round in it. Its lengths may change too; `None` if it cannot be read then.
pub fn changed(recording: &Recording, by: &[u8]) -> Option<Recording> {
    let mut bytes = write_film(&recording.film);
    for (surface, sent) in &recording.pictures {
        bytes.extend(write_picture(*surface, sent));
    }
    for [low, high, turned] in by.as_chunks::<3>().0 {
        let place = u16::from_le_bytes([*low, *high]) as usize;
        let size = bytes.len();
        bytes[place % size] ^= turned;
    }
    Recording::read(&bytes)
}

/// Writes a header bit by bit, as an encoder would.
#[derive(Clone, Debug, Default)]
pub struct Writer(Vec<bool>);

impl Writer {
    pub fn bits(mut self, value: u32, count: u32) -> Self {
        self.0.extend((0..count).rev().map(|at| value >> at & 1 == 1));
        self
    }
    /// The specifications' ue(v), as values and their widths.
    pub fn golomb_bits(value: u32) -> [(u32, u32); 2] {
        let size = (value + 1).ilog2();
        [(0, size), (value + 1, size + 1)]
    }
    pub fn golomb(self, value: u32) -> Self {
        let [(zeros, size), (value, width)] = Self::golomb_bits(value);
        self.bits(zeros, size).bits(value, width)
    }
    /// The specifications' se(v).
    pub fn signed(self, value: i32) -> Self {
        let twice = value.unsigned_abs() * 2;
        self.golomb(if value > 0 { twice - 1 } else { twice })
    }
    /// A 1 and zeros up to the end of a byte.
    pub fn end(mut self) -> Vec<u8> {
        self.0.push(true);
        let byte = |bits: &[bool]| (0..8).fold(0, |all, at| all << 1 | *bits.get(at).unwrap_or(&false) as u8);
        self.0.chunks(8).map(byte).collect()
    }
}

/// A structure of libva's as a player sends it: these fields, and 0 in all others.
#[macro_export]
macro_rules! sent {
    ($kind:ident { $($field:ident: $value:expr),* $(,)? }) => {{
        let mut all: $kind = $crate::border::plain::zeroed();
        let mut bytes = vec![0; std::mem::size_of::<$kind>()];
        $(
            all.$field = $value;
            let value = all.$field.to_le_bytes();
            let at = std::mem::offset_of!($kind, $field);
            bytes[at..at + value.len()].copy_from_slice(&value);
        )*
        bytes
    }};
}

fn number(from: &mut &[u8]) -> Option<u32> {
    let (bytes, rest) = from.split_first_chunk::<4>()?;
    *from = rest;
    Some(u32::from_le_bytes(*bytes))
}

/// The outer `None` is an early end, the inner one a run that was never there.
fn run(from: &mut &[u8]) -> Option<Option<Vec<u8>>> {
    let size = number(from)?;
    if size == NONE {
        return Some(None);
    }
    let (bytes, rest) = from.split_at_checked(size as usize)?;
    *from = rest;
    Some(Some(bytes.to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_read() {
        let film = Film {
            profile: 17,
            width: 64,
            height: 32,
            depth: 8,
        };
        let slice = Slice {
            parameters: vec![1, 2],
            data: vec![3].into(),
        };
        let sent = Sent {
            picture: vec![9; 5],
            matrix: None,
            slices: vec![slice.clone(), slice],
        };
        let bytes = [
            write_film(&film),
            write_picture(7, &sent),
            write_picture(8, &sent),
        ]
        .concat();
        let read = Recording::read(&bytes).unwrap();
        assert_eq!((read.film, read.pictures.len(), read.pictures[1].0), (film, 2, 8));
        assert_eq!(
            [write_film(&read.film), write_picture(7, &read.pictures[0].1)].concat(),
            bytes[..bytes.len() / 2 + 8]
        );
        assert!(Recording::read(&bytes[..bytes.len() - 1]).is_none());
    }
}
