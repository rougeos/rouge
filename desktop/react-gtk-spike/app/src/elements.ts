// Layer-shell props on GtkWindow, as in GTKX's own guide (jsx-elements, "Layer-shell windows").
import type * as Gtk from "@gtkx/gi/gtk";
import * as GtkNs from "@gtkx/gi/gtk";
import * as LayerShell from "@gtkx/gi/gtk4layershell";
import type { GtkWidgetProps, GtkWindowProps } from "@gtkx/jsx/gtk";
import { callVfunc } from "@gtkx/runtime/internal";
import { defineBehavior, defineElements } from "@gtkx/react/config";

declare module "@gtkx/jsx/gtk" {
    interface GtkWindowProps {
        layer?: LayerShell.Layer;
        anchor?: LayerShell.Edge[];
        exclusiveZone?: number | "auto";
    }
}

const { TOP, BOTTOM, LEFT, RIGHT } = LayerShell.Edge;

const layerShell = defineBehavior<Gtk.Window, GtkWindowProps>({
    update: (window, _prev, next) => {
        if (next.layer !== undefined) {
            if (!LayerShell.isLayerWindow(window)) LayerShell.initForWindow(window);
            LayerShell.setLayer(window, next.layer);
            for (const edge of [TOP, BOTTOM, LEFT, RIGHT]) {
                LayerShell.setAnchor(window, edge, next.anchor?.includes(edge) ?? false);
            }
            if (next.exclusiveZone === "auto") LayerShell.autoExclusiveZoneEnable(window);
            else LayerShell.setExclusiveZone(window, next.exclusiveZone ?? 0);
        }
        return ["layer", "anchor", "exclusiveZone"];
    },
});

// Stable ids for agents. GTK 4 exports a widget's GtkBuildable id over AT-SPI as the accessible
// id (Accessible.AccessibleId), but not its `name`. gtk_buildable_set_buildable_id is not public
// API, so the `name` prop is also written through the Buildable interface's set_id slot, which
// is what GtkBuilder does for `<object id="...">`.
const stableId = defineBehavior<Gtk.Widget, GtkWidgetProps>({
    update: (widget, prev, next) => {
        if (next.name && next.name !== prev?.name) {
            callVfunc(GtkNs.Buildable, "vfuncSetId", widget, [next.name]);
        }
        return []; // `name` is still applied as usual
    },
});

export default defineElements({ GtkWindow: { behaviors: [layerShell] }, GtkWidget: { behaviors: [stableId] } });
