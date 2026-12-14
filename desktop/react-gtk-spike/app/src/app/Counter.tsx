import * as Gtk from "@gtkx/gi/gtk";
import { GtkBox, GtkButton, GtkLabel } from "@gtkx/jsx/gtk";
import { useState } from "react";

export function Counter() {
    const [count, setCount] = useState(0);
    return (
        <GtkBox orientation={Gtk.Orientation.VERTICAL} spacing={10} cssClasses={["card"]}>
            <GtkLabel cssClasses={["h2"]} halign={Gtk.Align.START} accessibleRole={Gtk.AccessibleRole.HEADING}>
                Counter
            </GtkLabel>
            <GtkLabel cssClasses={["muted"]} halign={Gtk.Align.START} wrap>
                A button with useState. Native GTK 4 widgets, no browser engine in the process.
            </GtkLabel>
            <GtkBox spacing={8}>
                <GtkButton
                    name="counter-inc"
                    cssClasses={["primary"]}
                    label={`Clicked ${count} ${count === 1 ? "time" : "times"}`}
                    onClicked={() => setCount((c) => c + 1)}
                />
                <GtkButton name="counter-reset" label="Reset" onClicked={() => setCount(0)} />
            </GtkBox>
        </GtkBox>
    );
}
