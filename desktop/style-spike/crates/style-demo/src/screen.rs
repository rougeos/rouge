//! The test screen: only utility classes, no hand-written CSS. The same class strings are
//! used in `web/Screen.tsx`.

use dioxus_native::prelude::*;
use tw::tw;

const BTN_PRIMARY: &str = "rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-fg shadow-sm transition-colors duration-150 hover:bg-primary-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary active:scale-95 disabled:opacity-50 disabled:cursor-not-allowed";
const BTN_SECONDARY: &str = "rounded-lg border border-border bg-surface px-4 py-2 text-sm font-medium text-fg hover:bg-fg/5 active:bg-fg/10 focus-visible:ring-2 focus-visible:ring-primary";
const CARD: &str = "rounded-xl border border-border bg-surface p-5 shadow-md";
const CARD_TITLE: &str = "mb-3 text-xs font-semibold uppercase tracking-widest text-muted";

#[component]
pub fn Screen(dark: bool, on_toggle: EventHandler<()>) -> Element {
    let theme = if dark { "dark" } else { "light" };
    rsx! {
        div { id: "root", class: "{theme} min-h-screen bg-bg p-6 font-sans text-fg",
            div { class: "mx-auto flex max-w-6xl flex-col gap-5",
                // Flex row: heading and theme toggle.
                div { class: "flex items-center justify-between gap-4",
                    div {
                        h1 { id: "title", class: "text-3xl font-bold tracking-tight", "Utility classes on Blitz" }
                        // Checked at compile time: a class the generator does not know is an error.
                        p { id: "subtitle", class: tw!("text-sm text-muted"), "Every style on this screen is a utility class. No CSS file was written by hand." }
                    }
                    button { id: "toggle", class: "{BTN_SECONDARY} rounded-full", onclick: move |_| on_toggle.call(()),
                        if dark { "Light theme" } else { "Dark theme" }
                    }
                }
                div { class: "grid grid-cols-3 gap-5",
                    // 1. Card, heading, body, buttons and their states.
                    div { id: "card", class: "{CARD}",
                        h2 { class: "mb-2 text-xl font-semibold", "Card heading" }
                        p { class: "text-sm leading-relaxed text-muted",
                            "Body text in the muted colour, relaxed leading. The buttons below have hover, focus-visible, active and disabled states."
                        }
                        div { class: "mt-4 flex flex-wrap gap-2",
                            button { id: "btn-primary", class: BTN_PRIMARY, "Primary" }
                            button { id: "btn-secondary", class: BTN_SECONDARY, "Secondary" }
                            button { id: "btn-disabled", class: BTN_PRIMARY, disabled: true, "Disabled" }
                        }
                    }
                    // 2. Form row.
                    div { class: "{CARD}",
                        p { class: CARD_TITLE, "Form row" }
                        label { class: "mb-1 block text-sm font-medium", r#for: "email", "Email" }
                        div { class: "flex gap-2",
                            input { id: "email", class: "min-w-0 flex-1 rounded-md border border-border bg-bg px-3 py-2 text-sm placeholder:text-muted focus:border-primary focus:outline-none focus:ring-2 focus:ring-primary/30", placeholder: "you@example.org" }
                            button { class: BTN_PRIMARY, "Join" }
                        }
                        p { class: "mt-2 text-xs text-danger", "Helper text in the danger colour." }
                    }
                    // 3. Spacing and sizing scales.
                    div { class: "{CARD}",
                        p { class: CARD_TITLE, "Spacing and sizing" }
                        div { class: "flex items-end gap-2",
                            div { class: "size-2 rounded-sm bg-accent" }
                            div { class: "size-4 rounded-sm bg-accent" }
                            div { class: "size-6 rounded-sm bg-accent" }
                            div { class: "size-8 rounded-sm bg-accent" }
                            div { class: "size-12 rounded-sm bg-accent" }
                            div { class: "size-16 rounded-sm bg-accent" }
                        }
                        div { class: "mt-3 space-y-1",
                            div { id: "bar", class: "h-2 w-8 rounded-full bg-accent/70" }
                            div { class: "h-2 w-16 rounded-full bg-accent/70" }
                            div { class: "h-2 w-32 rounded-full bg-accent/70" }
                            div { class: "h-2 w-1/2 rounded-full bg-accent/70" }
                            div { class: "h-2 w-full rounded-full bg-accent/70" }
                        }
                    }
                    // 4. Typography scale and weights.
                    div { class: "{CARD}",
                        p { class: CARD_TITLE, "Typography" }
                        p { class: "text-xs", "text-xs 12px" }
                        p { class: "text-sm", "text-sm 14px" }
                        p { class: "text-base", "text-base 16px" }
                        p { class: "text-lg", "text-lg 18px" }
                        p { class: "text-2xl", "text-2xl 24px" }
                        div { class: "mt-2 flex flex-wrap gap-x-3 text-sm",
                            span { class: "font-light", "light" }
                            span { class: "font-normal", "normal" }
                            span { class: "font-medium", "medium" }
                            span { class: "font-semibold", "semibold" }
                            span { class: "font-bold", "bold" }
                            span { class: "italic", "italic" }
                            span { class: "underline decoration-primary decoration-2 underline-offset-4", "underline" }
                            span { class: "font-mono", "mono" }
                        }
                    }
                    // 5. Colour palette through CSS variables, and the dark variant.
                    div { class: "{CARD}",
                        p { class: CARD_TITLE, "Colours" }
                        div { class: "grid grid-cols-6 gap-2",
                            div { class: "h-8 rounded-md bg-primary" }
                            div { class: "h-8 rounded-md bg-accent" }
                            div { class: "h-8 rounded-md bg-success" }
                            div { class: "h-8 rounded-md bg-warning" }
                            div { class: "h-8 rounded-md bg-danger" }
                            div { class: "h-8 rounded-md bg-muted" }
                            div { class: "h-8 rounded-md bg-rose-500" }
                            div { class: "h-8 rounded-md bg-sky-500" }
                            div { class: "h-8 rounded-md bg-emerald-500" }
                            div { class: "h-8 rounded-md bg-amber-400" }
                            div { class: "h-8 rounded-md bg-primary/40" }
                            div { class: "h-8 rounded-md bg-linear-to-r from-primary to-accent" }
                        }
                        div { class: "mt-3 rounded-md bg-white p-2 text-sm text-black dark:bg-black dark:text-white",
                            "dark: variant flips this box"
                        }
                    }
                    // 6. Borders, radii, shadows, opacity.
                    div { class: "{CARD}",
                        p { class: CARD_TITLE, "Borders, radii, shadows, opacity" }
                        div { class: "flex gap-2",
                            div { class: "size-10 rounded-none border-2 border-accent" }
                            div { class: "size-10 rounded-md border-2 border-dashed border-accent" }
                            div { class: "size-10 rounded-xl border-4 border-dotted border-accent" }
                            div { class: "size-10 rounded-full border border-accent ring-2 ring-primary ring-offset-2" }
                            div { class: "size-10 rounded-lg border-t-4 border-primary bg-primary/10" }
                        }
                        div { class: "mt-4 flex gap-3",
                            div { class: "size-10 rounded-lg bg-surface shadow-sm", }
                            div { class: "size-10 rounded-lg bg-surface shadow-md" }
                            div { class: "size-10 rounded-lg bg-surface shadow-xl" }
                            div { class: "size-10 rounded-lg bg-surface shadow-2xl" }
                            div { class: "size-10 rounded-lg bg-surface shadow-lg shadow-primary/40" }
                        }
                        div { class: "mt-4 flex gap-2",
                            div { class: "size-6 rounded bg-fg opacity-25" }
                            div { class: "size-6 rounded bg-fg opacity-50" }
                            div { class: "size-6 rounded bg-fg opacity-75" }
                            div { class: "size-6 rounded bg-fg" }
                        }
                    }
                    // 7. Hover transition, truncation, line clamp.
                    div { class: "{CARD}",
                        p { class: CARD_TITLE, "Transition and truncation" }
                        div { id: "lift", class: "rounded-lg border border-border bg-bg p-3 text-sm shadow-sm transition-all duration-300 hover:-translate-y-1 hover:shadow-xl",
                            "Hover me: I lift and my shadow grows over 300 ms."
                        }
                        p { class: "mt-3 w-48 truncate text-sm", "A long single line that is cut off with an ellipsis at the end" }
                        p { class: "mt-2 line-clamp-2 text-sm text-muted",
                            "A paragraph clamped to two lines. It goes on long enough to need a third and a fourth line in a card this wide, so the clamp has something to cut."
                        }
                    }
                    // 8. Grid, responsive variant, container query.
                    div { class: "{CARD}",
                        p { class: CARD_TITLE, "Grid" }
                        div { class: "grid grid-cols-3 gap-2",
                            for i in 1..=6 {
                                div { key: "{i}", class: "rounded-md bg-accent/15 p-2 text-center text-sm", "{i}" }
                            }
                        }
                        p { class: "mt-3 text-xs text-muted", "1 column, md: 2, xl: 4 (viewport)" }
                        div { id: "responsive", class: "mt-1 grid grid-cols-1 gap-1 md:grid-cols-2 xl:grid-cols-4",
                            for i in 1..=4 {
                                div { key: "{i}", class: "rounded bg-success/20 p-1 text-center text-xs", "r{i}" }
                            }
                        }
                    }
                    div { class: "{CARD} @container",
                        p { class: CARD_TITLE, "Container query" }
                        div { id: "cq", class: "flex flex-col gap-2 @xs:flex-row",
                            div { class: "flex-1 rounded bg-warning/20 p-2 text-xs", "Column below 20rem of container width" }
                            div { class: "flex-1 rounded bg-warning/20 p-2 text-xs", "Row from 20rem (@xs)" }
                        }
                        ul { class: "mt-3 divide-y divide-border text-sm",
                            li { class: "py-1", "divide-y between" }
                            li { class: "py-1", "list items" }
                            li { class: "py-1", "with a border colour token" }
                        }
                    }
                }
            }
        }
    }
}
