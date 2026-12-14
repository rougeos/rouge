// Minimal app for the benchmark: a heading and a button, like the React-on-Blitz proof's hello.
import * as Gio from "@gtkx/gi/gio";
import * as Gtk from "@gtkx/gi/gtk";
import { GtkApplication, GtkApplicationWindow, GtkBox, GtkButton, GtkLabel } from "@gtkx/jsx/gtk";
import { createRoot, quit } from "@gtkx/react";
import { useState } from "react";

function Hello() {
    const [n, setN] = useState(0);
    return (
        <GtkApplication flags={Gio.ApplicationFlags.NON_UNIQUE}>
            <GtkApplicationWindow title={process.env.APP_TITLE ?? "hello"} defaultWidth={320} defaultHeight={200} onCloseRequest={quit}>
                <GtkBox orientation={Gtk.Orientation.VERTICAL} spacing={12} valign={Gtk.Align.CENTER} halign={Gtk.Align.CENTER}>
                    <GtkLabel label="Hello from React on GTK 4" />
                    <GtkButton label={`Clicked ${n}`} onClicked={() => setN(n + 1)} />
                </GtkBox>
            </GtkApplicationWindow>
        </GtkApplication>
    );
}

createRoot().render(<Hello />);
