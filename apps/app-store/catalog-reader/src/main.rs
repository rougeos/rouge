//! Software's catalog reader. The app checks the source and bundle before
//! using FlatPort details, and resolves competing icon claims across the catalog.

use flate2::read::MultiGzDecoder;
use quick_xml::{Reader, events::Event};
use serde_json::{Map, Value, json};
use std::{
    error::Error,
    fs::File,
    io::{self, BufReader, BufWriter, Read, Seek, Write},
    os::fd::FromRawFd,
    process::ExitCode,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const PACKED: u64 = 16 << 20;
const UNPACKED: u64 = 96 << 20;
const OUTPUT: usize = 24 << 20;

enum Field {
    Bundle,
    Label(&'static str),
    Icon(u16),
    FlatPort(&'static str),
}

// Only these seven keys can contribute to a record. Leave the code lists
// intact for Software to interpret, independently of the bundle architecture.
fn flatport_key(key: &str) -> Option<&'static str> {
    match key {
        "FlatPort::tier" => Some("tier"),
        "FlatPort::wayland" => Some("wayland"),
        "FlatPort::sandbox" => Some("sandbox"),
        "FlatPort::disclosures" => Some("disclosures"),
        "FlatPort::tested-version" => Some("testedVersion"),
        "FlatPort::tested-arch" => Some("testedArch"),
        "FlatPort::tested-date" => Some("testedDate"),
        _ => None,
    }
}

fn is_complete_flatport(fields: &Map<String, Value>) -> bool {
    let tested = ["testedVersion", "testedArch", "testedDate"].map(|key| fields.contains_key(key));
    ["tier", "wayland", "sandbox"]
        .iter()
        .all(|key| fields.contains_key(*key))
        && matches!(tested, [true, true, true] | [false, false, false])
}

// Match declaredIcons in listings.ts. The full name is a single ASCII leaf.
fn is_icon_name(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".png") else {
        return false;
    };
    name.len() <= 255
        && !stem.is_empty()
        && !stem.starts_with('.')
        && stem
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn catalog() -> Result<File> {
    let mut args = std::env::args_os().skip(1);
    let parent: libc::pid_t = args
        .next()
        .and_then(|s| s.into_string().ok())
        .ok_or("pid")?
        .parse()?;
    if parent <= 0 || args.next().is_some() {
        return Err("arguments".into());
    }

    let bound = |max| libc::rlimit {
        rlim_cur: max,
        rlim_max: max,
    };
    // SAFETY: calls on this process only. The limits live through each call.
    // dup gives us an owned descriptor only on success, even if 3 was missing.
    let mut file = unsafe {
        #[cfg(target_os = "linux")]
        if libc::prctl(
            libc::PR_SET_PDEATHSIG,
            libc::SIGKILL as libc::c_ulong,
            0usize,
            0usize,
            0usize,
        ) != 0
        {
            return Err(io::Error::last_os_error().into());
        }
        // The launcher could have exited before the signal was armed.
        if libc::getppid() != parent {
            return Err("parent".into());
        }
        // The macOS checkout rejects this address-space limit (EINVAL).
        #[cfg(target_os = "linux")]
        if libc::setrlimit(libc::RLIMIT_AS, &bound(64 << 20)) != 0 {
            return Err(io::Error::last_os_error().into());
        }
        if libc::setrlimit(libc::RLIMIT_CPU, &bound(5)) != 0 {
            return Err(io::Error::last_os_error().into());
        }
        let fd = libc::dup(3);
        if fd < 0 {
            return Err(io::Error::last_os_error().into());
        }
        File::from_raw_fd(fd)
    };
    let info = file.metadata()?;
    if !info.is_file() || info.len() > PACKED || file.stream_position()? != 0 {
        return Err("input".into());
    }
    Ok(file)
}

fn read() -> Result<()> {
    let mut input = catalog()?.take(PACKED + 1);
    let mut unpacked = MultiGzDecoder::new(&mut input).take(UNPACKED + 1);
    let mut xml = Reader::from_reader(BufReader::new(&mut unpacked).take(0));
    xml.config_mut().expand_empty_elements = true;
    xml.config_mut().enable_all_checks(true);
    let mut bytes = Vec::new();
    let mut output = BufWriter::new(io::stdout().lock());
    let mut remaining = OUTPUT;
    let mut send = |value: &Value| -> Result<()> {
        let line = value.to_string();
        remaining = remaining
            .checked_sub(line.len() + 1)
            .ok_or("output limit")?;
        writeln!(output, "{line}")?;
        Ok(())
    };

    let (mut depth, mut components, mut records) = (0, 0, 0);
    let (mut has_root, mut is_desktop) = (false, false);
    let mut listing = json!({});
    let mut bundles = Vec::<String>::new();
    let mut artwork = Vec::new();
    let (mut has_custom, mut is_in_custom) = (false, false);
    let mut flatport: Option<Map<String, Value>> = None;
    let mut field = None;
    let mut text = String::new();

    for _ in 0..8_000_000 {
        bytes.clear();
        xml.get_mut().set_limit(64 << 10);
        let event = xml.read_event_into(&mut bytes)?;
        if xml.get_ref().limit() == 0 {
            return Err("token limit".into());
        }
        let mut append = |s: &str| -> Result<()> {
            if depth < 3 && !s.trim().is_empty() {
                return Err("unexpected text".into());
            }
            if let Some(current) = &field {
                let size = text.len() + s.len();
                if let Field::FlatPort(key) = current {
                    let limit = if *key == "disclosures" { 1024 } else { 256 };
                    if size > limit || s.chars().any(char::is_control) {
                        flatport = None;
                        return Ok(());
                    }
                } else if size > 16 << 10 {
                    return Err("field limit".into());
                }
                text.push_str(s);
            }
            Ok(())
        };
        match event {
            Event::Start(element) => {
                depth += 1;
                // A malformed optional record must not hide ordinary listings.
                if matches!(field, Some(Field::FlatPort(_))) {
                    flatport = None;
                    field = None;
                    text.clear();
                }
                if depth > 40 || field.is_some() {
                    return Err("nesting".into());
                }
                let mut kind = String::new();
                let mut is_translated = false;
                let mut key = None;
                let (mut width, mut height, mut scale) = (None, None, Some(1));
                for (i, attr) in element.attributes().enumerate() {
                    if i >= 64 {
                        return Err("attribute limit".into());
                    }
                    let attr = attr?;
                    let value = attr.normalized_value(quick_xml::XmlVersion::Implicit1_0)?;
                    match attr.key.as_ref() {
                        b"type" => kind = value.into_owned(),
                        b"key" if is_in_custom && depth == 4 => key = flatport_key(&value),
                        b"xml:lang" => is_translated = !value.is_empty(),
                        b"width" => width = value.parse::<u16>().ok(),
                        b"height" => height = value.parse::<u16>().ok(),
                        b"scale" => scale = value.parse::<u16>().ok(),
                        _ => {}
                    }
                }
                match (depth, element.name().as_ref()) {
                    (1, b"components") if !has_root => has_root = true,
                    (2, b"component") => {
                        components += 1;
                        if components > 20_000 {
                            return Err("component limit".into());
                        }
                        is_desktop = matches!(kind.as_str(), "desktop-application" | "desktop");
                        listing = json!({});
                        has_custom = false;
                        flatport = None;
                    }
                    (1 | 2, _) => return Err("structure".into()),
                    (3, b"custom") if is_desktop => {
                        is_in_custom = true;
                        flatport = (!has_custom && !is_translated).then(Map::new);
                        has_custom = true;
                    }
                    (4, b"value") => {
                        if let (Some(key), Some(fields)) = (key, &flatport) {
                            if is_translated || fields.contains_key(key) {
                                flatport = None;
                            } else {
                                field = Some(Field::FlatPort(key));
                            }
                        }
                    }
                    (3, b"bundle") if is_desktop && kind == "flatpak" => {
                        field = Some(Field::Bundle)
                    }
                    (3, b"name") if is_desktop && !is_translated => {
                        field = Some(Field::Label("name"))
                    }
                    (3, b"summary") if is_desktop && !is_translated => {
                        field = Some(Field::Label("summary"))
                    }
                    (3, b"icon")
                        if is_desktop
                            && kind == "cached"
                            && scale == Some(1)
                            && width == height =>
                    {
                        if let Some(size @ (64 | 128)) = width {
                            field = Some(Field::Icon(size));
                        }
                    }
                    _ => {}
                }
            }
            Event::Text(t) => append(&t.decode()?)?,
            Event::CData(t) if depth >= 3 => append(&t.decode()?)?,
            Event::GeneralRef(r) if depth >= 3 => {
                if let Some(c) = r.resolve_char_ref()? {
                    append(&c.to_string())?;
                } else {
                    append(
                        quick_xml::escape::resolve_predefined_entity(&r.decode()?)
                            .ok_or("entity")?,
                    )?;
                }
            }
            Event::End(_) => {
                if let Some(key) = field.take() {
                    let value = text.trim();
                    match key {
                        Field::Bundle => {
                            if bundles.len() >= 16 || value.is_empty() {
                                return Err("bundle".into());
                            }
                            bundles.push(value.into());
                        }
                        Field::Label(key) if !value.is_empty() => listing[key] = value.into(),
                        Field::FlatPort(key) => {
                            if value.is_empty() || value != text {
                                flatport = None;
                            } else if let Some(fields) = &mut flatport {
                                fields.insert(key.into(), value.into());
                            }
                        }
                        Field::Icon(size) if is_icon_name(&text) => {
                            // Truncation could make a disputed name appear uncontested.
                            if artwork.len() >= 16 {
                                return Err("icon limit".into());
                            }
                            artwork.push(json!({
                                "type": "cached", "width": size, "height": size, "name": text
                            }));
                        }
                        _ => {}
                    }
                    text.clear();
                }
                if depth == 3 {
                    is_in_custom = false;
                }
                if depth == 2 {
                    // Component-wide test details cannot identify one of several bundles.
                    if bundles.len() == 1
                        && let Some(fields) = flatport.take().filter(is_complete_flatport)
                    {
                        listing["flatport"] = Value::Object(fields);
                    }
                    if !artwork.is_empty() {
                        listing["artwork"] = Value::Array(std::mem::take(&mut artwork));
                    }
                    for bundle in bundles.drain(..) {
                        records += 1;
                        if records > 30_000 {
                            return Err("record limit".into());
                        }
                        listing["bundle"] = bundle.into();
                        send(&listing)?;
                    }
                }
                depth -= 1;
            }
            Event::Eof => {
                // Drain through gzip's trailer. A limit may itself look like EOF.
                if !has_root || depth != 0 || unpacked.limit() == 0 || input.limit() == 0 {
                    return Err("incomplete".into());
                }
                send(&json!({ "records": records, "components": components }))?;
                output.flush()?;
                return Ok(());
            }
            Event::Decl(_) if !has_root => {}
            Event::Comment(_) => {}
            _ => return Err("unsupported XML".into()),
        }
    }
    Err("event limit".into())
}

fn main() -> ExitCode {
    if read().is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
