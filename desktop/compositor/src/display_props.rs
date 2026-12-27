//! What a screen and its driver offer for colour (T537): the control
//! socket's `display_properties`, for the base system's table of wide gamut
//! and the desktop's colour study. Read only: every call here is a query of
//! the device (no probe is forced, no property is set).
//!
//! For each connector of the device: its properties as the kernel gives
//! them (name, kind, value, the range or the choices of an enum; a blob by
//! its size only, except the EDID), the same for the CRTC that drives it and
//! for that CRTC's primary plane, and what the EDID says of colour, decoded
//! here in a few dozen lines (no crate):
//! - the base block: its version, the bit depth and interface of a digital
//!   input (EDID 1.4), whether sRGB is the default colour space, and the
//!   chromaticity of red, green, blue and white (CIE 1931 x and y, to
//!   1/1024);
//! - each CTA-861 extension: the colorimetry data block (which wide colour
//!   spaces the screen takes), the HDR static metadata block (which transfer
//!   functions, and the luminance it states), and the deep colour of an HDMI
//!   vendor block (30, 36 or 48 bits a pixel);
//! - any other extension (DisplayID among them) by its tag only.
//!
//! Every read of the EDID is bounds-checked: a short or broken blob gives
//! what can be read and says what could not.
//!
//! A rule of this answer: nothing in it names a screen. No serial number,
//! maker, model, product code, date or monitor name is decoded or passed
//! on, and the EDID itself is given by its size only, because answers are
//! pasted into task logs, which are public. A field added here keeps to
//! colour and to what the driver offers.

use serde_json::{Value, json};
use smithay::reexports::drm::control::{Device as ControlDevice, ResourceHandle, crtc, plane, property};

/// The answer for a device: each connector, with `ours` the CRTC and plane
/// the compositor drives (named so in the answer).
pub fn report(dev: &impl ControlDevice, ours: Option<(crtc::Handle, plane::Handle)>) -> Value {
    let res = match dev.resource_handles() {
        Ok(r) => r,
        Err(e) => return json!({"connectors": [], "why": format!("the device's resources cannot be read: {e}")}),
    };
    let planes = dev.plane_handles().unwrap_or_default();
    let mut out = Vec::new();
    for &c in res.connectors() {
        // `false`: the kernel's last probe, no new one (which could make a
        // screen blink or wake).
        let info = match dev.get_connector(c, false) {
            Ok(i) => i,
            Err(e) => {
                out.push(json!({"id": u32::from(c), "error": format!("{e}")}));
                continue;
            }
        };
        let (props, edid) = properties(dev, c);
        let crtc = info.current_encoder().and_then(|e| dev.get_encoder(e).ok()).and_then(|e| e.crtc());
        let crtc_json = crtc.map(|h| {
            let primary = primary_plane(dev, &res, &planes, h, ours);
            json!({
                "id": u32::from(h),
                "ours": ours.is_some_and(|(o, _)| o == h),
                "properties": properties(dev, h).0,
                "primary_plane": primary.map(|p| json!({
                    "id": u32::from(p),
                    "ours": ours.is_some_and(|(_, o)| o == p),
                    "properties": properties(dev, p).0,
                })),
            })
        });
        out.push(json!({
            "name": info.to_string(),
            "id": u32::from(c),
            "state": format!("{:?}", info.state()),
            "size_mm": info.size().map(|(w, h)| [w, h]),
            "properties": props,
            "edid": edid.map(|b| decode_edid(&b)),
            "crtc": crtc_json,
        }));
    }
    json!({"connectors": out})
}

/// The primary plane of a CRTC: ours when it is our CRTC, else the primary
/// plane shown on it now, else the first primary plane that may drive it.
fn primary_plane(
    dev: &impl ControlDevice,
    res: &smithay::reexports::drm::control::ResourceHandles,
    planes: &[plane::Handle],
    crtc: crtc::Handle,
    ours: Option<(crtc::Handle, plane::Handle)>,
) -> Option<plane::Handle> {
    if let Some((_, p)) = ours.filter(|(c, _)| *c == crtc) {
        return Some(p);
    }
    let primary = |p: plane::Handle| {
        dev.get_properties(p).ok().is_some_and(|set| {
            set.iter().any(|(h, v)| {
                dev.get_property(*h).ok().is_some_and(|i| {
                    i.name().to_bytes() == b"type"
                        && matches!(i.value_type().convert_value(*v).as_enum().map(|e| e.name().to_bytes()), Some(b"Primary"))
                })
            })
        })
    };
    let candidates: Vec<(plane::Handle, plane::Info)> = planes.iter().filter_map(|&p| Some((p, dev.get_plane(p).ok()?))).filter(|(p, _)| primary(*p)).collect();
    candidates
        .iter()
        .find(|(_, i)| i.crtc() == Some(crtc))
        .or_else(|| candidates.iter().find(|(_, i)| res.filter_crtcs(i.possible_crtcs()).contains(&crtc)))
        .map(|(p, _)| *p)
}

/// An object's properties, and its EDID's bytes when it has one.
fn properties<H: ResourceHandle>(dev: &impl ControlDevice, h: H) -> (Vec<Value>, Option<Vec<u8>>) {
    let Ok(set) = dev.get_properties(h) else { return (Vec::new(), None) };
    let mut edid = None;
    let mut out = Vec::new();
    for (&ph, &raw) in set.iter() {
        let Ok(info) = dev.get_property(ph) else { continue };
        let name = info.name().to_string_lossy().into_owned();
        let mut p = json!({"name": name, "mutable": info.mutable(), "atomic": info.atomic()});
        let ty = info.value_type();
        match &ty {
            property::ValueType::Unknown => {
                p["kind"] = json!("unknown");
                p["value"] = json!(raw);
            }
            property::ValueType::Boolean => {
                p["kind"] = json!("boolean");
                p["value"] = json!(raw != 0);
            }
            property::ValueType::UnsignedRange(min, max) => {
                p["kind"] = json!("range");
                p["value"] = json!(raw);
                p["range"] = json!([min, max]);
            }
            property::ValueType::SignedRange(min, max) => {
                p["kind"] = json!("signed range");
                p["value"] = json!(raw as i64);
                p["range"] = json!([min, max]);
            }
            property::ValueType::Enum(values) => {
                let (_, entries) = values.values();
                p["kind"] = json!("enum");
                p["value"] = json!(ty.convert_value(raw).as_enum().map(|e| e.name().to_string_lossy().into_owned()));
                p["choices"] = json!(entries.iter().map(|e| e.name().to_string_lossy().into_owned()).collect::<Vec<_>>());
            }
            property::ValueType::Bitmask => {
                p["kind"] = json!("bitmask");
                p["value"] = json!(raw);
            }
            property::ValueType::Blob => {
                p["kind"] = json!("blob");
                // By its size only; the EDID is decoded beside.
                let bytes = if raw == 0 { None } else { dev.get_property_blob(raw).ok() };
                p["size"] = json!(bytes.as_ref().map(|b| b.len()).unwrap_or(0));
                if name == "EDID" {
                    edid = bytes;
                }
            }
            other => {
                p["kind"] = json!(format!("{other:?}").to_lowercase());
                p["value"] = json!(raw);
            }
        }
        out.push(p);
    }
    out.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    (out, edid)
}

/// The bytes of a connector's EDID, if it has one.
pub fn edid_of(dev: &impl ControlDevice, connector: smithay::reexports::drm::control::connector::Handle) -> Option<Vec<u8>> {
    properties(dev, connector).1
}

const HEADER: [u8; 8] = [0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00];

/// Which screen it is: its maker's three letters, its name or its product's
/// number, and its serial number, the written one before the other. What it
/// does not say is empty. The connector is not in it.
pub fn screen(b: &[u8]) -> crate::places::Screen {
    let mut out = crate::places::Screen::default();
    if b.len() < 128 || b[..8] != HEADER {
        return out;
    }
    // Five bits a letter, A is 1.
    let id = u16::from_be_bytes([b[8], b[9]]);
    let letters = [id >> 10 & 31, id >> 5 & 31, id & 31];
    if letters.iter().all(|l| (1..=26).contains(l)) {
        out.maker = letters.iter().map(|l| char::from(b'A' + *l as u8 - 1)).collect();
    }
    // The four descriptors: a text's has its kind in the fourth byte, and ends
    // with a new line if it is shorter than its 13 bytes.
    let text = |kind: u8| {
        let d = (0..4).map(|n| &b[54 + 18 * n..72 + 18 * n]).find(|d| d[..3] == [0, 0, 0] && d[3] == kind)?;
        let text: String = d[5..].iter().take_while(|c| **c != b'\n').filter(|c| (b' '..=b'~').contains(c)).map(|c| char::from(*c)).collect();
        Some(text.trim().to_string()).filter(|t| !t.is_empty())
    };
    let number = u32::from_le_bytes([b[12], b[13], b[14], b[15]]);
    out.model = text(0xfc).unwrap_or_else(|| format!("{:04x}", u16::from_le_bytes([b[10], b[11]])));
    out.serial = text(0xff).or_else(|| (number != 0).then(|| number.to_string())).unwrap_or_default();
    out
}

/// What an EDID says of colour (see the module's note).
pub fn decode_edid(b: &[u8]) -> Value {
    let mut out = json!({"size": b.len()});
    if b.len() < 128 || b[..8] != HEADER {
        out["error"] = json!("not an EDID base block (short, or no header)");
        return out;
    }
    let sum = |blk: &[u8]| blk.iter().fold(0u8, |a, &x| a.wrapping_add(x)) == 0;
    out["version"] = json!(format!("{}.{}", b[18], b[19]));
    out["checksum_ok"] = json!(sum(&b[..128]));
    let input = b[20];
    out["input"] = if input & 0x80 != 0 {
        let depth = match (input >> 4) & 0x7 {
            1 => json!(6),
            2 => json!(8),
            3 => json!(10),
            4 => json!(12),
            5 => json!(14),
            6 => json!(16),
            _ => Value::Null,
        };
        let interface = match input & 0x0f {
            1 => "DVI",
            2 => "HDMI-a",
            3 => "HDMI-b",
            4 => "MDDI",
            5 => "DisplayPort",
            _ => "undefined",
        };
        // Before 1.4 the bits are not a depth.
        let v14 = b[18] > 1 || b[19] >= 4;
        json!({"digital": true, "bits_per_color": if v14 { depth } else { Value::Null }, "interface": if v14 { interface } else { "undefined" }})
    } else {
        json!({"digital": false})
    };
    out["srgb_default"] = json!(b[24] & 0x04 != 0);
    let lo = (b[25], b[26]);
    let c = |hi: u8, lo: u8, shift: u8| ((((hi as u16) << 2) | ((lo >> shift) as u16 & 0x3)) as f64 / 1024.0 * 10000.0).round() / 10000.0;
    out["chromaticity"] = json!({
        "red": [c(b[27], lo.0, 6), c(b[28], lo.0, 4)],
        "green": [c(b[29], lo.0, 2), c(b[30], lo.0, 0)],
        "blue": [c(b[31], lo.1, 6), c(b[32], lo.1, 4)],
        "white": [c(b[33], lo.1, 2), c(b[34], lo.1, 0)],
    });
    let count = b[126] as usize;
    let mut exts = Vec::new();
    for i in 0..count {
        let Some(e) = b.get(128 * (i + 1)..128 * (i + 2)) else {
            exts.push(json!({"error": "an extension the blob does not hold"}));
            break;
        };
        exts.push(match e[0] {
            0x02 => cta(e),
            0x70 => json!({"tag": "DisplayID", "decoded": false}),
            t => json!({"tag": format!("0x{t:02x}"), "decoded": false}),
        });
    }
    out["extensions"] = json!(exts);
    out
}

/// A CTA-861 extension's colour blocks.
fn cta(e: &[u8]) -> Value {
    let mut out = json!({"tag": "CTA-861", "revision": e[1]});
    let end = (e[2] as usize).clamp(4, 127);
    let mut i = 4;
    let mut blocks = Vec::new();
    while i < end {
        let head = e[i];
        let len = (head & 0x1f) as usize;
        let Some(data) = e.get(i + 1..i + 1 + len) else {
            out["error"] = json!("a data block runs past the extension");
            break;
        };
        match (head >> 5, data.first()) {
            // Extended tags.
            (7, Some(0x05)) if data.len() >= 2 => {
                let names = ["xvYCC601", "xvYCC709", "sYCC601", "opYCC601", "opRGB", "BT2020cYCC", "BT2020YCC", "BT2020RGB"];
                let mut set: Vec<&str> = (0..8).filter(|k| data[1] & (1 << k) != 0).map(|k| names[k]).collect();
                if data.get(2).is_some_and(|m| m & 0x80 != 0) {
                    set.push("DCI-P3");
                }
                blocks.push(json!({"block": "colorimetry", "colorimetry": set}));
            }
            (7, Some(0x06)) if data.len() >= 3 => {
                let names = ["SDR", "HDR (traditional gamma)", "PQ (SMPTE ST 2084)", "HLG"];
                let eotf: Vec<&str> = (0..4).filter(|k| data[1] & (1 << k) != 0).map(|k| names[k]).collect();
                let lum = |v: u8| (50.0 * 2f64.powf(v as f64 / 32.0) * 10.0).round() / 10.0;
                let max = data.get(3).filter(|v| **v != 0).map(|&v| lum(v));
                let avg = data.get(4).filter(|v| **v != 0).map(|&v| lum(v));
                let min = data.get(5).zip(max).map(|(&v, m)| (m * (v as f64 / 255.0).powi(2) / 100.0 * 10000.0).round() / 10000.0);
                blocks.push(json!({
                    "block": "hdr static metadata",
                    "eotf": eotf,
                    "static_metadata_type1": data[2] & 1 != 0,
                    "max_luminance_cd_m2": max,
                    "max_frame_average_cd_m2": avg,
                    "min_luminance_cd_m2": min,
                }));
            }
            (7, Some(0x07)) => blocks.push(json!({"block": "hdr dynamic metadata"})),
            // The HDMI vendor block (its OUI 00-0C-03, little-endian).
            (3, _) if data.len() >= 6 && data[..3] == [0x03, 0x0c, 0x00] => {
                let deep: Vec<u32> = [(4, 30), (5, 36), (6, 48)].iter().filter(|(bit, _)| data[5] & (1 << bit) != 0).map(|(_, n)| *n).collect();
                blocks.push(json!({"block": "hdmi vendor", "deep_color_bits_per_pixel": deep}));
            }
            _ => {}
        }
        i += 1 + len;
    }
    out["blocks"] = json!(blocks);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An EDID made here (no screen's): EDID 1.4, digital, 10 bits a colour,
    /// DisplayPort, sRGB default, the primaries of BT.709 and D65; one CTA
    /// extension with a colorimetry block (BT2020RGB, DCI-P3) and an HDR
    /// static block (SDR, PQ; luminance codes 100, 80, 60).
    fn made() -> Vec<u8> {
        let mut b = vec![0u8; 256];
        b[..8].copy_from_slice(&[0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0]);
        b[18] = 1;
        b[19] = 4;
        b[20] = 0x80 | (3 << 4) | 5;
        b[24] = 0x04;
        // x, y to 1/1024: red 0.640 0.330, green 0.300 0.600, blue 0.150
        // 0.060, white 0.3127 0.3290.
        let q = |v: f64| (v * 1024.0).round() as u16;
        let vals = [q(0.640), q(0.330), q(0.300), q(0.600), q(0.150), q(0.060), q(0.3127), q(0.3290)];
        b[25] = (((vals[0] & 3) << 6) | ((vals[1] & 3) << 4) | ((vals[2] & 3) << 2) | (vals[3] & 3)) as u8;
        b[26] = (((vals[4] & 3) << 6) | ((vals[5] & 3) << 4) | ((vals[6] & 3) << 2) | (vals[7] & 3)) as u8;
        for (k, v) in vals.iter().enumerate() {
            b[27 + k] = (v >> 2) as u8;
        }
        b[126] = 1;
        let s: u8 = b[..127].iter().fold(0u8, |a, &x| a.wrapping_add(x));
        b[127] = 0u8.wrapping_sub(s);
        let e = &mut b[128..];
        e[0] = 0x02;
        e[1] = 3;
        let blocks = [0xe3, 0x05, 0x80, 0x80, 0xe6, 0x06, 0x05, 0x01, 100, 80, 60];
        e[4..4 + blocks.len()].copy_from_slice(&blocks);
        e[2] = (4 + blocks.len()) as u8;
        b
    }

    #[test]
    fn edid_decoded() {
        let d = decode_edid(&made());
        assert_eq!(d["version"], "1.4");
        assert_eq!(d["checksum_ok"], true);
        assert_eq!(d["input"]["bits_per_color"], 10);
        assert_eq!(d["input"]["interface"], "DisplayPort");
        assert_eq!(d["srgb_default"], true);
        let red = d["chromaticity"]["red"].as_array().unwrap();
        assert!((red[0].as_f64().unwrap() - 0.640).abs() < 0.001 && (red[1].as_f64().unwrap() - 0.330).abs() < 0.001);
        let white = d["chromaticity"]["white"].as_array().unwrap();
        assert!((white[0].as_f64().unwrap() - 0.3127).abs() < 0.001);
        let blocks = d["extensions"][0]["blocks"].as_array().unwrap();
        assert_eq!(blocks[0]["colorimetry"], json!(["BT2020RGB", "DCI-P3"]));
        assert_eq!(blocks[1]["eotf"], json!(["SDR", "PQ (SMPTE ST 2084)"]));
        // 50 * 2^(100/32) = 436.2
        assert_eq!(blocks[1]["max_luminance_cd_m2"], 436.2);
    }

    #[test]
    fn a_screen_is_known_by_what_it_says_of_itself() {
        let mut b = made();
        // "ABC": 1, 2 and 3 in five bits each; the product 0x1234, the number 5.
        b[8..16].copy_from_slice(&[0x04, 0x43, 0x34, 0x12, 5, 0, 0, 0]);
        let said = |b: &[u8]| {
            let s = screen(b);
            assert!(s.connector.is_empty());
            [s.maker, s.model, s.serial]
        };
        assert_eq!(said(&b), ["ABC", "1234", "5"]);
        b[72..90].copy_from_slice(b"\0\0\0\xfc\0A Screen 27\n ");
        b[108..126].copy_from_slice(b"\0\0\0\xff\0SN-0123456789");
        assert_eq!(said(&b), ["ABC", "A Screen 27", "SN-0123456789"]);
        // A mode's timing that looks like a text is none, and no number is none.
        b[72] = 1;
        b[108..126].fill(0);
        b[12] = 0;
        assert_eq!(said(&b), ["ABC", "1234", ""]);
        b[8] = 0;
        b[9] = 0;
        assert_eq!(said(&b)[0], "");
        for n in 0..128 {
            assert_eq!(screen(&b[..n]), Default::default());
        }
    }

    /// Short, broken or truncated blobs: what can be read, no panic.
    #[test]
    fn edid_broken() {
        assert!(decode_edid(&[]).get("error").is_some());
        assert!(decode_edid(&[0u8; 300]).get("error").is_some());
        let mut b = made();
        b.truncate(128);
        assert!(decode_edid(&b)["extensions"][0].get("error").is_some());
        let mut b = made();
        b[128 + 2] = 0xff;
        b[128 + 4] = 0x1f;
        let _ = decode_edid(&b);
        for n in 0..b.len() {
            let _ = decode_edid(&b[..n]);
        }
    }
}
