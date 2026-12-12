//! The UI kit's stylesheet, produced in Rust with no Node and no external tool.
//!
//! An app developer writes only utility classes in markup. At build time the app's
//! `build.rs` calls [`generate_for_dir`] on its own sources; the result is one CSS string
//! (design tokens, the preflight reset, and a rule for each utility class found), which the
//! app embeds with `include_str!`.
//!
//! The generator is `encre-css` (Tailwind v4 class names and semantics), configured here with
//! the kit's design tokens: semantic colours that are CSS variables, so the dark theme is a
//! variable swap on a `.dark` ancestor.

use encre_css::config::DarkMode;
use encre_css::{Config, Preflight};
use std::path::Path;

/// Design tokens. Light values on `:root`, dark values on any `.dark` ancestor.
pub const TOKENS: &str = r#"/* kit tokens */
:root, .light {
  --bg: #f6f5f8; --surface: #ffffff; --fg: #1c1a22; --muted: #6b6676; --border: #dcd7e3;
  --primary: #c2185b; --primary-hover: #a3134c; --primary-fg: #ffffff;
  --accent: #3949ab; --success: #2e7d32; --warning: #e65100; --danger: #c62828;
}
.dark {
  --bg: #131118; --surface: #1f1c26; --fg: #ece9f1; --muted: #a39dae; --border: #3a3544;
  --primary: #f06292; --primary-hover: #f48fb1; --primary-fg: #1b0a12;
  --accent: #8c9eff; --success: #81c784; --warning: #ffb74d; --danger: #ef9a9a;
}
"#;

/// The semantic colour names, usable with every colour utility (`bg-`, `text-`, `border-`,
/// `ring-`, `outline-`, ...), with or without an opacity modifier (`bg-primary/20`).
pub const COLORS: &[&str] = &[
    "bg", "surface", "fg", "muted", "border", "primary", "primary-hover", "primary-fg", "accent",
    "success", "warning", "danger",
];

const FONT_SANS: &str = "\"Noto Sans\", \"DejaVu Sans\", sans-serif";

/// The generator configuration with the kit's theme.
pub fn config() -> Config {
    let mut c = Config::default();
    for name in COLORS {
        c.theme.colors.add(*name, format!("var(--{name})"));
    }
    c.theme.dark_mode = DarkMode::new_class(".dark");
    c.preflight = Preflight::new_full().font_family_sans(FONT_SANS);
    c
}

/// The configuration used to test a single class (no preflight, so the output is only the
/// class's own rules).
fn bare_config() -> Config {
    let mut c = config();
    c.preflight = Preflight::new_none();
    c
}

/// Generate the stylesheet for the given sources (any text: Rust, TSX, HTML).
pub fn generate(sources: &[&str]) -> String {
    let css = encre_css::generate(sources.iter().copied(), &config());
    format!("{TOKENS}\n{css}\n")
}

/// Generate the stylesheet for a list of class names (the fixed, complete set).
pub fn generate_classes(classes: &[String]) -> String {
    let joined = classes.join(" ");
    generate(&[&format!("class=\"{joined}\"")])
}

/// Read every `.rs`, `.tsx`, `.ts` and `.html` file under `dir`, recursively.
pub fn read_sources(dir: &Path) -> Vec<(std::path::PathBuf, String)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if matches!(p.extension().and_then(|x| x.to_str()), Some("rs" | "tsx" | "ts" | "html")) {
                if let Ok(s) = std::fs::read_to_string(&p) {
                    out.push((p, s));
                }
            }
        }
    }
    out.sort();
    out
}

/// Generate the stylesheet for every class that appears in the sources under `dir`.
pub fn generate_for_dir(dir: &Path) -> String {
    let files = read_sources(dir);
    let texts: Vec<&str> = files.iter().map(|(_, s)| s.as_str()).collect();
    generate(&texts)
}

/// Whether `class` is a utility the generator knows (produces at least one rule for).
pub fn is_known(class: &str) -> bool {
    // Wrap in a class attribute so the scanner sees exactly this one token.
    let css = encre_css::generate([format!("class=\"{class}\"").as_str()], &bare_config());
    css.contains('{')
}

/// Classes in a space-separated class string that the generator does not know.
pub fn unknown_classes(classes: &str) -> Vec<String> {
    classes.split_whitespace().filter(|c| !is_known(c)).map(str::to_string).collect()
}

/// Count top-level and nested style rules, roughly: one per `{` that opens a selector block.
pub fn rule_count(css: &str) -> usize {
    css.lines().filter(|l| l.trim_end().ends_with('{') && !l.trim_start().starts_with('@')).count()
}

/// A complete utility set of the kind a design system would ship: the full spacing,
/// sizing, typography, colour, border, radius, shadow and opacity scales, with the
/// interactive variants on the utilities where they make sense, and the responsive variants
/// on layout. `palette` adds Tailwind's 22-hue default palette to the colour utilities.
pub fn full_set(palette: bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let spacing: Vec<String> = [
        "0", "px", "0.5", "1", "1.5", "2", "2.5", "3", "3.5", "4", "5", "6", "7", "8", "9", "10", "11", "12",
        "14", "16", "20", "24", "28", "32", "36", "40", "44", "48", "52", "56", "60", "64", "72", "80", "96",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let space_props = [
        "p", "px", "py", "pt", "pr", "pb", "pl", "m", "mx", "my", "mt", "mr", "mb", "ml", "gap", "gap-x",
        "gap-y", "space-x", "space-y",
    ];
    let size_props = ["w", "h", "size", "min-w", "min-h", "max-w", "max-h", "inset", "top", "right", "bottom", "left"];
    let mut layout: Vec<String> = Vec::new();
    for p in space_props {
        for s in &spacing {
            layout.push(format!("{p}-{s}"));
        }
    }
    for p in ["m", "mx", "my", "mt", "mr", "mb", "ml"] {
        layout.push(format!("{p}-auto"));
        for s in &spacing[1..] {
            layout.push(format!("-{p}-{s}"));
        }
    }
    for p in size_props {
        for s in &spacing {
            layout.push(format!("{p}-{s}"));
        }
        for s in ["auto", "full", "screen", "min", "max", "fit", "1/2", "1/3", "2/3", "1/4", "3/4"] {
            layout.push(format!("{p}-{s}"));
        }
    }
    for s in ["3xs", "2xs", "xs", "sm", "md", "lg", "xl", "2xl", "3xl", "4xl", "5xl", "6xl", "7xl", "prose"] {
        layout.push(format!("max-w-{s}"));
    }
    for d in [
        "block", "inline-block", "inline", "flex", "inline-flex", "grid", "inline-grid", "hidden", "contents",
        "flex-row", "flex-col", "flex-row-reverse", "flex-col-reverse", "flex-wrap", "flex-nowrap", "flex-1",
        "flex-auto", "flex-none", "grow", "grow-0", "shrink", "shrink-0", "items-start", "items-center",
        "items-end", "items-stretch", "items-baseline", "justify-start", "justify-center", "justify-end",
        "justify-between", "justify-around", "justify-evenly", "self-start", "self-center", "self-end",
        "self-stretch", "content-start", "content-center", "place-items-center", "place-content-center",
        "relative", "absolute", "fixed", "sticky", "static", "overflow-hidden", "overflow-auto",
        "overflow-scroll", "overflow-x-auto", "overflow-y-auto", "overflow-visible", "truncate",
        "text-ellipsis", "whitespace-nowrap", "whitespace-normal", "whitespace-pre", "break-words", "break-all",
        "line-clamp-1", "line-clamp-2", "line-clamp-3", "line-clamp-4", "aspect-square", "aspect-video",
        "box-border", "box-content", "@container", "isolate", "z-0", "z-10", "z-20", "z-30", "z-40", "z-50",
        "order-first", "order-last", "visible", "invisible",
    ] {
        layout.push(d.to_string());
    }
    for n in 1..=12 {
        layout.push(format!("grid-cols-{n}"));
        layout.push(format!("grid-rows-{n}"));
        layout.push(format!("col-span-{n}"));
        layout.push(format!("row-span-{n}"));
        layout.push(format!("col-start-{n}"));
        layout.push(format!("order-{n}"));
    }
    // Responsive and container variants on layout.
    let mut responsive = Vec::new();
    let resp_base: Vec<&String> = layout
        .iter()
        .filter(|c| {
            c.starts_with("flex")
                || c.starts_with("grid")
                || c.starts_with("col-span")
                || c.starts_with("hidden")
                || c.starts_with("block")
                || c.starts_with("p-")
                || c.starts_with("px-")
                || c.starts_with("gap-")
                || c.starts_with("w-")
                || c.starts_with("max-w-")
        })
        .collect();
    for v in ["sm", "md", "lg", "xl", "@sm", "@md", "@lg"] {
        for c in &resp_base {
            responsive.push(format!("{v}:{c}"));
        }
    }

    // Typography.
    let mut typo: Vec<String> = Vec::new();
    for s in ["xs", "sm", "base", "lg", "xl", "2xl", "3xl", "4xl", "5xl", "6xl", "7xl", "8xl", "9xl"] {
        typo.push(format!("text-{s}"));
    }
    for w in ["thin", "extralight", "light", "normal", "medium", "semibold", "bold", "extrabold", "black"] {
        typo.push(format!("font-{w}"));
    }
    for l in ["none", "tight", "snug", "normal", "relaxed", "loose", "3", "4", "5", "6", "7", "8", "9", "10"] {
        typo.push(format!("leading-{l}"));
    }
    for t in ["tighter", "tight", "normal", "wide", "wider", "widest"] {
        typo.push(format!("tracking-{t}"));
    }
    for t in [
        "text-left", "text-center", "text-right", "text-justify", "italic", "not-italic", "underline",
        "line-through", "no-underline", "uppercase", "lowercase", "capitalize", "normal-case", "font-sans",
        "font-serif", "font-mono", "tabular-nums", "antialiased", "select-none", "select-text",
        "cursor-pointer", "cursor-default", "cursor-not-allowed", "cursor-text", "pointer-events-none",
    ] {
        typo.push(t.to_string());
    }

    // Colour utilities, with opacity modifiers.
    let mut colors: Vec<String> = COLORS.iter().map(|s| s.to_string()).collect();
    colors.extend(["white", "black", "transparent", "current"].iter().map(|s| s.to_string()));
    if palette {
        for hue in [
            "slate", "gray", "zinc", "neutral", "stone", "red", "orange", "amber", "yellow", "lime", "green",
            "emerald", "teal", "cyan", "sky", "blue", "indigo", "violet", "purple", "fuchsia", "pink", "rose",
        ] {
            for shade in ["50", "100", "200", "300", "400", "500", "600", "700", "800", "900", "950"] {
                colors.push(format!("{hue}-{shade}"));
            }
        }
    }
    let color_props = ["bg", "text", "border", "ring", "outline", "fill", "stroke", "divide", "placeholder", "shadow"];
    let mut color_cls: Vec<String> = Vec::new();
    for p in color_props {
        for c in &colors {
            color_cls.push(format!("{p}-{c}"));
            if COLORS.contains(&c.as_str()) && matches!(p, "bg" | "text" | "border") {
                for o in ["5", "10", "20", "30", "50", "70", "80", "90"] {
                    color_cls.push(format!("{p}-{c}/{o}"));
                }
            }
        }
    }

    // Borders, radii, shadows, rings, opacity, transitions, transforms.
    let mut deco: Vec<String> = Vec::new();
    for b in ["border", "border-0", "border-2", "border-4", "border-8", "border-t", "border-r", "border-b", "border-l",
        "border-x", "border-y", "border-solid", "border-dashed", "border-dotted", "border-none", "divide-x", "divide-y",
        "ring", "ring-0", "ring-1", "ring-2", "ring-4", "ring-8", "ring-inset", "outline", "outline-none",
        "outline-0", "outline-1", "outline-2", "outline-4", "outline-offset-0", "outline-offset-1",
        "outline-offset-2", "outline-offset-4", "outline-dashed"] {
        deco.push(b.to_string());
    }
    for side in ["", "-t", "-r", "-b", "-l", "-tl", "-tr", "-bl", "-br"] {
        for r in ["none", "xs", "sm", "md", "lg", "xl", "2xl", "3xl", "4xl", "full"] {
            deco.push(format!("rounded{side}-{r}"));
        }
        deco.push(format!("rounded{side}"));
    }
    for s in ["shadow-2xs", "shadow-xs", "shadow-sm", "shadow", "shadow-md", "shadow-lg", "shadow-xl", "shadow-2xl",
        "shadow-none", "inset-shadow-sm", "inset-shadow-xs", "drop-shadow-sm", "drop-shadow-md", "drop-shadow-lg"] {
        deco.push(s.to_string());
    }
    for o in [0, 5, 10, 20, 25, 30, 40, 50, 60, 70, 75, 80, 90, 95, 100] {
        deco.push(format!("opacity-{o}"));
    }
    for t in ["transition", "transition-all", "transition-colors", "transition-opacity", "transition-shadow",
        "transition-transform", "transition-none", "ease-linear", "ease-in", "ease-out", "ease-in-out"] {
        deco.push(t.to_string());
    }
    for d in [75, 100, 150, 200, 300, 500, 700, 1000] {
        deco.push(format!("duration-{d}"));
        deco.push(format!("delay-{d}"));
    }
    for s in [0, 50, 75, 90, 95, 100, 105, 110, 125, 150] {
        deco.push(format!("scale-{s}"));
    }
    for t in ["0", "0.5", "1", "2", "4", "full", "1/2"] {
        deco.push(format!("translate-x-{t}"));
        deco.push(format!("translate-y-{t}"));
        deco.push(format!("-translate-x-{t}"));
        deco.push(format!("-translate-y-{t}"));
    }
    for r in [0, 1, 2, 3, 6, 12, 45, 90, 180] {
        deco.push(format!("rotate-{r}"));
    }
    for b in ["blur-none", "blur-xs", "blur-sm", "blur", "blur-md", "blur-lg", "blur-xl", "backdrop-blur-sm",
        "backdrop-blur", "backdrop-blur-md", "backdrop-blur-lg"] {
        deco.push(b.to_string());
    }

    // Interactive and theme variants on colour, decoration and opacity utilities.
    let mut variants_out = Vec::new();
    let variant_base: Vec<&String> = color_cls
        .iter()
        .filter(|c| !palette || COLORS.iter().any(|k| c.ends_with(k) || c.contains(&format!("-{k}/"))))
        .chain(deco.iter().filter(|c| {
            c.starts_with("shadow") || c.starts_with("opacity") || c.starts_with("scale") || c.starts_with("ring")
                || c.starts_with("outline") || c.starts_with("translate") || c.starts_with("-translate")
        }))
        .collect();
    for v in ["hover", "focus", "focus-visible", "active", "disabled", "dark", "group-hover", "aria-selected"] {
        for c in &variant_base {
            variants_out.push(format!("{v}:{c}"));
        }
    }

    out.extend(layout);
    out.extend(responsive);
    out.extend(typo);
    out.extend(color_cls);
    out.extend(deco);
    out.extend(variants_out);
    out
}
