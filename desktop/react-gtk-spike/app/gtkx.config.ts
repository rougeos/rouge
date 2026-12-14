import { defineConfig } from "@gtkx/config";

export default defineConfig({
    applicationId: "dev.example.GtkSpike",
    // gtk4-layer-shell, for the panel anchored to a screen edge (src/elements.ts).
    libraries: ["Gtk4LayerShell-1.0"],
    elements: { behaviors: "./src/elements.ts" },
});
