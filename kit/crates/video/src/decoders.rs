//! What may play (D479): the elements GStreamer may choose for a file, by name. Everything else is
//! `unsupported`, whatever else is installed: never the decoders of `codecs-extra`'s FFmpeg.

pub const ALLOWED: &[&str] = &[
    // Files: WebM, Matroska, MP4.
    "matroskademux",
    "qtdemux",
    // What reads a stream's frames apart, ahead of a decoder. They decode nothing.
    "vp9parse",
    "av1parse",
    "h264parse",
    "h265parse",
    "opusparse",
    "vorbisparse",
    "flacparse",
    "mpegaudioparse",
    // The free formats, on the processor.
    "vp8dec",
    "vp9dec",
    "dav1ddec",
    "av1dec",
    "opusdec",
    "vorbisdec",
    "flacdec",
    "mpg123audiodec",
    // On the video chip: VA-API, and V4L2 (a Mac's). H.264 and H.265 play by these only.
    "vavp8dec",
    "vavp9dec",
    "vaav1dec",
    "vah264dec",
    "vah265dec",
    "v4l2slvp8dec",
    "v4l2slvp9dec",
    "v4l2slav1dec",
    "v4l2slh264dec",
    "v4l2slh265dec",
    "v4l2vp8dec",
    "v4l2vp9dec",
    "v4l2h264dec",
    "v4l2h265dec",
];
