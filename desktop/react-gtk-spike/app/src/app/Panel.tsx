import * as Gtk from "@gtkx/gi/gtk";
import * as LayerShell from "@gtkx/gi/gtk4layershell";
import { GtkBox, GtkButton, GtkLabel, GtkWindow } from "@gtkx/jsx/gtk";
import { useEffect, useState } from "react";

const { TOP, LEFT, RIGHT } = LayerShell.Edge;

/** A top panel through wlr-layer-shell (gtk4-layer-shell), rendered from React. */
export function Panel() {
    const [now, setNow] = useState(() => new Date());
    const [clicks, setClicks] = useState(0);
    useEffect(() => {
        // One update a minute would do for a real clock; seconds make the update visible here.
        const t = setInterval(() => setNow(new Date()), 1000);
        return () => clearInterval(t);
    }, []);
    return (
        <GtkWindow
            title="panel"
            cssClasses={["panel"]}
            layer={LayerShell.Layer.TOP}
            anchor={[TOP, LEFT, RIGHT]}
            exclusiveZone="auto"
            defaultHeight={34}
        >
            <GtkBox spacing={8}>
                <GtkButton name="panel-menu" cssClasses={["ghost"]} label={`Menu (${clicks})`} onClicked={() => setClicks(clicks + 1)} />
                <GtkLabel hexpand />
                <GtkLabel name="panel-clock" cssClasses={["clock"]}>
                    {now.toLocaleTimeString()}
                </GtkLabel>
            </GtkBox>
        </GtkWindow>
    );
}
