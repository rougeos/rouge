//! What a file is, from its first bytes alone. Nothing here decodes anything.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Jpeg,
    Png,
    Avif,
    Svg,
    Webp,
    Gif,
    Jxl,
    Tiff,
    Bmp,
    Pdf,
}

/// How many bytes `Kind::of` wants to see.
pub const HEAD: usize = 4096;

/// Each kind, its name in requests and answers, and the picture library's name for it.
const NAMES: [(Kind, &str, &str); 10] = [
    (Kind::Jpeg, "jpeg", "image/jpeg"),
    (Kind::Png, "png", "image/png"),
    (Kind::Avif, "avif", "image/avif"),
    (Kind::Svg, "svg", "image/svg+xml"),
    (Kind::Webp, "webp", "image/webp"),
    (Kind::Gif, "gif", "image/gif"),
    (Kind::Jxl, "jxl", "image/jxl"),
    (Kind::Tiff, "tiff", "image/tiff"),
    (Kind::Bmp, "bmp", "image/bmp"),
    (Kind::Pdf, "pdf", "application/pdf"),
];

impl Kind {
    pub fn name(self) -> &'static str {
        NAMES.iter().find(|n| n.0 == self).unwrap().1
    }

    pub fn mime(self) -> &'static str {
        NAMES.iter().find(|n| n.0 == self).unwrap().2
    }

    pub fn from_name(name: &str) -> Option<Kind> {
        NAMES.iter().find(|n| n.1 == name).map(|n| n.0)
    }

    /// Drawn at any size: it has no pixels of its own to enlarge.
    pub fn is_vector(self) -> bool {
        matches!(self, Kind::Svg | Kind::Pdf)
    }

    pub fn of(head: &[u8]) -> Option<Kind> {
        let at = |i: usize, b: &[u8]| head.get(i..i + b.len()) == Some(b);
        if at(0, b"\xff\xd8\xff") {
            return Some(Kind::Jpeg);
        }
        if at(0, b"\x89PNG\r\n\x1a\n") {
            return Some(Kind::Png);
        }
        if at(0, b"GIF87a") || at(0, b"GIF89a") {
            return Some(Kind::Gif);
        }
        if at(0, b"RIFF") && at(8, b"WEBP") {
            return Some(Kind::Webp);
        }
        if at(0, b"\xff\x0a") || at(0, b"\0\0\0\x0cJXL \r\n\x87\n") {
            return Some(Kind::Jxl);
        }
        // A camera's CR2 is a TIFF with a mark of its own: not one of ours.
        if (at(0, b"II*\0") || at(0, b"MM\0*")) && !at(8, b"CR\x02\0") {
            return Some(Kind::Tiff);
        }
        // "BM" alone could begin a text, so the size of the header after it must be one there is.
        if at(0, b"BM") && [12, 40, 52, 56, 64, 108, 124].iter().any(|n| at(14, &[*n, 0, 0, 0])) {
            return Some(Kind::Bmp);
        }
        if at(4, b"ftyp") {
            return is_avif(head).then_some(Kind::Avif);
        }
        if svg_start(head).is_some() {
            return Some(Kind::Svg);
        }
        // Readers of PDF take the mark anywhere in the first 1,024 bytes.
        let early = &head[..head.len().min(1024)];
        early.windows(5).any(|w| w == b"%PDF-").then_some(Kind::Pdf)
    }
}

/// AVIF by its main brand, or by its compatible ones when the main one is that of any picture in
/// this container. HEIC has the same container and other brands.
fn is_avif(head: &[u8]) -> bool {
    let size = head.get(..4).map_or(0, |b| u32::from_be_bytes(b.try_into().unwrap()) as usize);
    let mut brands = head[8..size.clamp(8, head.len())].chunks_exact(4);
    let is_ours = |brand: &[u8]| brand == b"avif" || brand == b"avis";
    match brands.next() {
        Some(b"mif1" | b"msf1" | b"miaf") => brands.skip(1).any(is_ours), // After a version.
        main => main.is_some_and(is_ours),
    }
}

/// Where the root element begins, when it is `svg`: after a byte order mark, white space, the XML
/// declaration, comments and a document type.
pub fn svg_start(head: &[u8]) -> Option<usize> {
    let mut i = if head.starts_with(b"\xef\xbb\xbf") { 3 } else { 0 };
    let after = |i: usize, end: &[u8]| {
        head[i..].windows(end.len()).position(|w| w == end).map(|p| i + p + end.len())
    };
    loop {
        while head.get(i)?.is_ascii_whitespace() {
            i += 1;
        }
        let rest = &head[i..];
        if rest.starts_with(b"<?") {
            i = after(i, b"?>")?;
        } else if rest.starts_with(b"<!--") {
            i = after(i, b"-->")?;
        } else if rest.starts_with(b"<!DOCTYPE") {
            let end = after(i, b">")?;
            // One with declarations of its own, in brackets, ends after them.
            i = if head[i..end].contains(&b'[') { after(after(i, b"]")?, b">")? } else { end };
        } else {
            let name = rest.strip_prefix(b"<")?;
            let end = name.iter().position(|c| c.is_ascii_whitespace() || matches!(c, b'>' | b'/'))?;
            return (&name[..end] == b"svg" || name[..end].ends_with(b":svg")).then_some(i);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_by_their_first_bytes() {
        let bmp = [b"BM".as_slice(), &[0; 12], &[40, 0, 0, 0]].concat();
        let cases: &[(&[u8], Option<Kind>)] = &[
            (b"\xff\xd8\xff\xe0", Some(Kind::Jpeg)),
            (b"\x89PNG\r\n\x1a\n....", Some(Kind::Png)),
            (b"GIF89a", Some(Kind::Gif)),
            (b"RIFF\x01\x02\x03\x04WEBPVP8 ", Some(Kind::Webp)),
            (b"RIFF\x01\x02\x03\x04WAVEfmt ", None),
            (b"\xff\x0a\0", Some(Kind::Jxl)),
            (b"II*\0\x08\0\0\0", Some(Kind::Tiff)),
            (b"II*\0\x10\0\0\0CR\x02\0", None),
            (b"II*\0\x10\0\0\0CREW", Some(Kind::Tiff)),
            (&bmp, Some(Kind::Bmp)),
            (b"BMW is a car maker, and so on", None),
            (b"\0\0\0\x1cftypavif\0\0\0\0avifmif1miaf", Some(Kind::Avif)),
            (b"\0\0\0\x1cftypmif1\0\0\0\0avifmiafMA1B", Some(Kind::Avif)),
            (b"\0\0\0\x18ftypheic\0\0\0\0mif1heic", None),
            (b"\0\0\0\x18ftypmif1\0\0\0\0heicmif1", None),
            // The number after the main brand is a version, whatever it looks like.
            (b"\0\0\0\x18ftypmif1avifheicmif1", None),
            (b"\0\0\0\x18ftypmsf1\0\0\0\0avismsf1", Some(Kind::Avif)),
            (b"\xff\xff\xff\xffftyp", None),
            (b"%PDF-1.7", Some(Kind::Pdf)),
            (b"junk\n%PDF-1.7", Some(Kind::Pdf)),
            (b"", None),
            (b"plain text", None),
        ];
        for (head, kind) in cases {
            assert_eq!(Kind::of(head), *kind, "{:?}", String::from_utf8_lossy(head));
        }
    }

    #[test]
    fn svg_by_its_root_element() {
        for yes in [
            "<svg/>",
            "\u{feff}<?xml version='1.0'?>\n<!-- <html> -->\n<svg xmlns='x'>",
            "<!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \"x\"><svg>",
            "<!DOCTYPE svg [ <!ENTITY a \"b>\"> ]>\n<svg:svg xmlns:svg='x'>",
        ] {
            assert_eq!(Kind::of(yes.as_bytes()), Some(Kind::Svg), "{yes}");
        }
        for no in ["<html><svg/></html>", "<?xml version='1.0'?>", "<!-- <svg> ", "<svgs>", "< svg>", "<svg"] {
            assert_eq!(Kind::of(no.as_bytes()), None, "{no}");
        }
    }
}
