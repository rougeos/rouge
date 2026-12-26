The Rust interface for apps written in Rust (specs/13-app-framework.md, section 3) will go here; not started.

To export from the start: `kit_core::fs` (`rename_without_replacing`, D505, `move_without_replacing`
and `open_regular_file`), which apps written in TSX have as `@rouge-kit/fs`.

Reserved: `use_display_scale() -> f64`, what `useDisplayScale` is in TSX (the scale of the display
the component is shown on, always a number). kit-core tells it already (`Event::DisplayScale`).

Reserved: `use_view_size(&element) -> Option<Size>`, what `useViewSize` is in TSX (the laid-out size
of an element in points, none before its first layout), with the settled form. kit-core tells it
already (the prop `follows_size`, `Event::Size`).
