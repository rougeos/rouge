//! The helper's command line.

use crate::kind::Kind;
use crate::size::{Ask, MAX_PIXELS, MAX_SIDE};

/// The longest a request may take, in seconds.
pub const MAX_SECONDS: u32 = 10;
/// The longest side of a picture made of pixels that is decoded at all.
pub const MAX_SOURCE: u32 = 32_768;

#[derive(Clone, PartialEq, Debug)]
pub struct Request {
    pub ask: Ask,
    pub page: u32,
    pub kinds: Option<Vec<Kind>>,
    pub max_source: u32,
    pub seconds: u32,
    pub background: bool,
    pub in_flatpak: bool,
}

impl Request {
    pub fn parse(args: &[String]) -> Result<Request, String> {
        let mut ask = None;
        let mut r = Request {
            ask: Ask::Facts,
            page: 1,
            kinds: None,
            max_source: MAX_SOURCE,
            seconds: MAX_SECONDS,
            background: false,
            in_flatpak: false,
        };
        let mut seen = Vec::new();
        let mut args = args.iter();
        while let Some(name) = args.next() {
            if seen.contains(&name) {
                return Err(format!("{name} is given twice"));
            }
            seen.push(name);
            let mut value = || args.next().ok_or(format!("{name} needs a value"));
            let size = match name.as_str() {
                "--fit" => Some(Ask::Fit as fn(u32, u32) -> Ask),
                "--fill" => Some(Ask::Fill as fn(u32, u32) -> Ask),
                _ => None,
            };
            match name.as_str() {
                "--fit" | "--fill" | "--facts" | "--sizes" if ask.is_some() => {
                    return Err("only one of --fit, --fill, --facts and --sizes".into());
                }
                "--fit" | "--fill" => {
                    let v = value()?;
                    let (w, h) = v.split_once('x').ok_or(format!("{name} takes WxH"))?;
                    let (w, h) = (number(name, w, MAX_SIDE)?, number(name, h, MAX_SIDE)?);
                    if name == "--fill" && w as u64 * h as u64 > MAX_PIXELS {
                        return Err(format!("--fill of more than {MAX_PIXELS} pixels"));
                    }
                    ask = size.map(|s| s(w, h));
                }
                "--facts" => ask = Some(Ask::Facts),
                "--sizes" => ask = Some(Ask::Sizes),
                "--page" => r.page = number(name, value()?, i32::MAX as u32)?,
                "--kinds" => {
                    let of = |n: &str| Kind::from_name(n).ok_or(format!("--kinds: {n:?} is no kind"));
                    r.kinds = Some(value()?.split(',').map(of).collect::<Result<_, _>>()?);
                }
                "--max-source" => r.max_source = number(name, value()?, u32::MAX)?.min(MAX_SOURCE),
                "--max-seconds" => r.seconds = number(name, value()?, u32::MAX)?.min(MAX_SECONDS),
                "--background" => r.background = true,
                "--in-flatpak" => r.in_flatpak = true,
                _ => return Err(format!("unknown argument {name:?}")),
            }
        }
        r.ask = ask.ok_or("one of --fit, --fill, --facts and --sizes is needed")?;
        if r.ask == Ask::Sizes && seen.iter().any(|name| *name == "--page") {
            return Err("--sizes is for all pages: no --page".into());
        }
        Ok(r)
    }
}

/// A whole number from 1 to `max`, written in digits alone.
fn number(name: &str, text: &str, max: u32) -> Result<u32, String> {
    let digits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let n = if digits { text.parse().ok() } else { None };
    n.filter(|n| (1..=max).contains(n)).ok_or(format!("{name} takes a whole number from 1 to {max}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> Result<Request, String> {
        Request::parse(&line.split_whitespace().map(String::from).collect::<Vec<_>>())
    }

    #[test]
    fn a_request() {
        let r = parse("--fit 1040x650 --page 3 --kinds jpeg,pdf --max-source 4096 --max-seconds 60 --background").unwrap();
        assert_eq!((r.ask, r.page, r.max_source, r.seconds), (Ask::Fit(1040, 650), 3, 4096, MAX_SECONDS));
        assert_eq!(r.kinds, Some(vec![Kind::Jpeg, Kind::Pdf]));
        assert!(r.background && !r.in_flatpak);
        assert_eq!(parse("--facts").unwrap().ask, Ask::Facts);
        assert_eq!(parse("--sizes --background").unwrap().ask, Ask::Sizes);
        assert!(parse("--fit 8192x8192").is_ok());
    }

    #[test]
    fn mistakes() {
        for line in [
            "", "--fit", "--fit 10", "--fit 0x5", "--fit 8193x5", "--fit +5x5", "--fit 5x5x5", "--fill 8192x8192",
            "--fit 5x5 --facts", "--facts --facts", "--facts --page 0", "--facts --page 1 --page 2", "--facts --kinds heic",
            "--facts --kinds", "--sizes --facts", "--fit 5x5 --sizes", "--sizes --page 1", "--page 2 --sizes", "--facts --max-seconds 1.5", "--facts --verbose", "picture.jpg",
        ] {
            assert!(parse(line).is_err(), "{line}");
        }
    }
}
