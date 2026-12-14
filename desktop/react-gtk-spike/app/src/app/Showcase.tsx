import * as Gtk from "@gtkx/gi/gtk";
import { GtkBox, GtkButton, GtkLabel, GtkRevealer } from "@gtkx/jsx/gtk";
import { useState } from "react";

/** Keep the JavaScript thread busy for 2 s, as a heavy handler or a big parse would. GTK's main
 * loop runs on this thread too (GTKX drives GLib from Node's event loop), so this shows what
 * stalls: tools/boundary.sh watches frames, scrolling and typing meanwhile. */
function busy() {
    setTimeout(() => {
        const t0 = Date.now();
        console.log(JSON.stringify({ event: "busy-start", at: t0 }));
        while (Date.now() - t0 < 2000) {
            // spin
        }
        console.log(JSON.stringify({ event: "busy-end", at: Date.now() }));
    }, 0);
}

/** The custom-themed screen: rounded corners, soft shadows, a gradient, transitions. */
export function Showcase() {
    const [up, setUp] = useState(false);
    const [open, setOpen] = useState(false);
    const [pulse, setPulse] = useState(false);
    return (
        <GtkBox orientation={Gtk.Orientation.VERTICAL} spacing={14}>
            <GtkBox orientation={Gtk.Orientation.VERTICAL} spacing={4} cssClasses={["hero"]}>
                <GtkLabel cssClasses={["h2"]} xalign={0}>
                    Our own look
                </GtkLabel>
                <GtkLabel xalign={0} wrap>
                    GTK 4 CSS from a clean slate: rounded corners, layered soft shadows, gradients, transitions.
                </GtkLabel>
            </GtkBox>
            <GtkBox spacing={12} halign={Gtk.Align.CENTER}>
                {["#d9363e", "#f08c2e", "#2f8f5b", "#2b6fd6", "#8e2bd6"].map((c) => (
                    <GtkBox key={c} cssClasses={["swatch"]} style={{ background: c }} />
                ))}
            </GtkBox>
            <GtkBox
                orientation={Gtk.Orientation.VERTICAL}
                spacing={8}
                cssClasses={up ? ["card", "lift", "up"] : ["card", "lift"]}
            >
                <GtkLabel cssClasses={["h2"]} xalign={0}>
                    A card that lifts
                </GtkLabel>
                <GtkLabel cssClasses={["muted"]} xalign={0} wrap>
                    The transform and shadow are CSS transitions run by GTK on its frame clock, not by JavaScript.
                </GtkLabel>
                <GtkBox spacing={8}>
                    <GtkButton name="theme-lift" cssClasses={["primary"]} label={up ? "Drop" : "Lift"} onClicked={() => setUp(!up)} />
                    <GtkButton name="theme-reveal" label={open ? "Hide details" : "Show details"} onClicked={() => setOpen(!open)} />
                    <GtkButton name="theme-pulse" label={pulse ? "Stop pulse" : "Pulse"} onClicked={() => setPulse(!pulse)} />
                    <GtkButton name="theme-block" label="Busy JS 2 s" onClicked={busy} />
                </GtkBox>
                <GtkRevealer
                    revealChild={open}
                    transitionType={Gtk.RevealerTransitionType.SLIDE_DOWN}
                    transitionDuration={250}
                >
                    <GtkLabel cssClasses={["muted"]} xalign={0} wrap>
                        A GtkRevealer slide: a native GTK transition, driven by a prop.
                    </GtkLabel>
                </GtkRevealer>
            </GtkBox>
            <GtkBox halign={Gtk.Align.CENTER}>
                <GtkBox cssClasses={pulse ? ["swatch", "pulse"] : ["swatch"]} style={{ background: "#d9363e" }} />
            </GtkBox>
        </GtkBox>
    );
}
