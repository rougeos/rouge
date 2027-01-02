//! The renderer's limits on what a file may make it do (patches/rune/README.md).

use rune_font::{FontRef, Fvar, GposKern};

fn be16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_be_bytes());
}

fn be32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_be_bytes());
}

#[test]
fn a_stroke_has_a_limit_on_its_pieces() {
    use rune_svg::path_stroke::{PathBuilder, PathStroker, Stroke};
    let strokes = |from: (f32, f32), by: (f32, f32), to: (f32, f32), width: f32| {
        let mut path = PathBuilder::new();
        path.move_to(from.0, from.1);
        path.quad_to(by.0, by.1, to.0, to.1);
        let mut out = Default::default();
        let is_drawn = PathStroker::default().stroke_into(&path.finish().unwrap(), &Stroke::new(width), 1.0, &mut out);
        is_drawn.then(|| out.points().len())
    };
    assert!(strokes((4.0, 60.0), (32.0, -20.0), (60.0, 60.0), 4.0).is_some());
    // Refused, or drawn in few pieces: never as many as the curve's size would ask for.
    assert!(strokes((0.0, 0.0), (0.0, 1e9), (1e9, 0.0), 1e9).is_none_or(|points| points < 50_000));
}

/// A collection that names `count` faces.
fn collection(count: u32) -> Vec<u8> {
    let mut out = b"ttcf".to_vec();
    be32(&mut out, 0x0001_0000);
    be32(&mut out, count);
    out.resize(12 + 4 * count as usize, 0);
    out
}

/// A variation table of `count` axes.
fn axes(count: u16) -> Vec<u8> {
    let mut out = Vec::new();
    for v in [1, 0, 16, 2, count, 20, 0, count * 4 + 4] {
        be16(&mut out, v);
    }
    out.resize(16 + 20 * count as usize, 0);
    out
}

/// A `GPOS` whose one script names the `kern` feature `named` times, and the feature `lookups` lookups.
fn kerning(named: u16, lookups: u16) -> Vec<u8> {
    let mut script = Vec::new();
    be16(&mut script, 1);
    script.extend_from_slice(b"DFLT");
    be16(&mut script, 8);
    for v in [4, 0, 0, 0xFFFF, named] {
        be16(&mut script, v);
    }
    script.resize(script.len() + 2 * named as usize, 0);
    let mut feature = Vec::new();
    be16(&mut feature, 1);
    feature.extend_from_slice(b"kern");
    for v in [8, 0, lookups] {
        be16(&mut feature, v);
    }
    feature.resize(feature.len() + 2 * lookups as usize, 0);
    let mut out = Vec::new();
    for v in [1, 0, 10, 10 + script.len() as u16, 10 + (script.len() + feature.len()) as u16] {
        be16(&mut out, v);
    }
    out.extend(script);
    out.extend(feature);
    for v in [1, 4, 2, 0, 0] {
        be16(&mut out, v);
    }
    out
}

#[test]
fn a_collection_has_a_limit_on_its_faces() {
    assert_eq!(rune_font::face_count(&collection(4)).ok(), Some(4));
    assert!(rune_font::face_count(&collection(2000)).is_ok_and(|faces| faces <= 1024));
}

#[test]
fn a_font_has_a_limit_on_its_axes() {
    assert!(Fvar::parse(&axes(4)).is_ok());
    assert!(Fvar::parse(&axes(300)).is_err());
}

#[test]
fn a_kerning_list_that_is_named_again_is_read_once() {
    assert!(GposKern::parse(&kerning(2, 4)).is_ok());
    assert!(GposKern::parse(&kerning(100, 1000)).is_ok());
}

/// `font` with a colour glyph `glyph` of `nested` composites, one inside the other.
fn layered(font: &[u8], glyph: u16, nested: u32) -> Vec<u8> {
    let mut colr = Vec::new();
    be16(&mut colr, 1);
    be16(&mut colr, 0);
    be32(&mut colr, 0);
    be32(&mut colr, 0);
    be16(&mut colr, 0);
    for offset in [34, 0, 0, 0, 0] {
        be32(&mut colr, offset);
    }
    be32(&mut colr, 1);
    be16(&mut colr, glyph);
    be32(&mut colr, 10);
    for i in 0..nested {
        // The source is the next one, the backdrop the solid fill after the last.
        colr.push(32);
        colr.extend_from_slice(&[0, 0, 8, 3]);
        colr.extend_from_slice(&(8 * (nested - i)).to_be_bytes()[1..]);
    }
    colr.extend_from_slice(&[2, 0, 0, 0x40, 0]);
    let mut cpal = Vec::new();
    for v in [0, 1, 1, 1] {
        be16(&mut cpal, v);
    }
    be32(&mut cpal, 14);
    be16(&mut cpal, 0);
    cpal.extend_from_slice(&[0, 0, 255, 255]);

    let u16_at = |at: usize| u16::from_be_bytes([font[at], font[at + 1]]);
    let u32_at = |at: usize| u32::from_be_bytes(font[at..at + 4].try_into().unwrap()) as usize;
    let mut tables: Vec<([u8; 4], Vec<u8>)> = (0..u16_at(4) as usize)
        .map(|i| 12 + 16 * i)
        .map(|r| (font[r..r + 4].try_into().unwrap(), font[u32_at(r + 8)..u32_at(r + 8) + u32_at(r + 12)].to_vec()))
        .filter(|(tag, _)| tag != b"COLR" && tag != b"CPAL")
        .collect();
    tables.push((*b"COLR", colr));
    tables.push((*b"CPAL", cpal));
    tables.sort_by_key(|t| t.0);
    let mut out = font[..4].to_vec();
    for v in [tables.len() as u16, 0, 0, 0] {
        be16(&mut out, v);
    }
    let mut offset = 12 + 16 * tables.len();
    for (tag, data) in &tables {
        out.extend_from_slice(tag);
        be32(&mut out, 0);
        be32(&mut out, offset as u32);
        be32(&mut out, data.len() as u32);
        offset += data.len().next_multiple_of(4);
    }
    for (_, data) in &tables {
        out.extend_from_slice(data);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    out
}

#[test]
fn a_color_glyph_has_a_limit_on_its_layers() {
    let font = include_bytes!("../../../fonts/files/InterVariable.ttf");
    let drawn = |nested| {
        let data = layered(font, 10, nested);
        let font = FontRef::from_index(&data, 0).unwrap();
        rune_text_raster::raster::colr::rasterize_rgba(&font, 10, 64.0, &[]).is_some()
    };
    assert!(drawn(2));
    assert!(!drawn(30));
}

#[test]
fn an_edge_too_flat_for_a_float_does_not_blank_the_lines_it_crosses() {
    use rune_svg::{Command, Mask, Point};
    let path = [
        Command::MoveTo(Point::new(2e38, 0.0)),
        Command::LineTo(Point::new(-2e38, 0.5)),
        Command::LineTo(Point::new(-2e38, 8.0)),
        Command::LineTo(Point::new(2e38, 8.0)),
        Command::Close,
    ];
    let (pixels, _) = Mask::new(&path).size(8, 8).render();
    assert!(pixels[32..40].iter().all(|&v| v == 255));
    assert!(pixels[0..8].iter().all(|&v| v > 0), "the first line was blanked: {:?}", &pixels[0..8]);
}
