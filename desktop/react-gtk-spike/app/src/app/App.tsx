import * as Gio from "@gtkx/gi/gio";
import * as Gtk from "@gtkx/gi/gtk";
import { GtkApplication, GtkApplicationWindow, GtkBox, GtkButton } from "@gtkx/jsx/gtk";
import { quit } from "@gtkx/react";
import { useState } from "react";
import { watchWindow } from "../frames.ts";
import { Counter } from "./Counter.tsx";
import { TextAndList } from "./TextAndList.tsx";
import { Tasks } from "./Tasks.tsx";
import { Bench } from "./Bench.tsx";
import { Showcase } from "./Showcase.tsx";
import { Panel } from "./Panel.tsx";
import { setUi, useUi } from "./model.ts";

const TABS = [
    ["counter", "Counter"],
    ["list", "Text & list"],
    ["tasks", "Tasks"],
    ["bench", "1,000 rows"],
    ["theme", "Theme"],
] as const;
type Tab = (typeof TABS)[number][0];

export function App() {
    // Several instances run side by side in the benchmark, so the application is not unique.
    return (
        <GtkApplication flags={Gio.ApplicationFlags.NON_UNIQUE}>
            <MainWindow />
            {process.env.APP_PANEL ? <Panel /> : null}
        </GtkApplication>
    );
}

function MainWindow() {
    const tab = useUi<Tab>("app.tab", "counter");
    const [win, setWin] = useState<Gtk.ApplicationWindow | null>(null);
    watchWindow(win);
    return (
        <GtkApplicationWindow
            ref={setWin}
            title={process.env.APP_TITLE ?? "React on GTK 4"}
            defaultWidth={460}
            defaultHeight={620}
            onCloseRequest={quit}
        >
            <GtkBox orientation={Gtk.Orientation.VERTICAL} spacing={12} cssClasses={["app"]}>
                <GtkBox spacing={2} cssClasses={["tabbar"]} halign={Gtk.Align.START}>
                    {TABS.map(([id, label]) => (
                        <GtkButton
                            key={id}
                            name={`tab-${id}`}
                            label={label}
                            cssClasses={id === tab ? ["tab", "on"] : ["tab"]}
                            onClicked={() => setUi("app.tab", id)}
                        />
                    ))}
                </GtkBox>
                {tab === "counter" && <Counter />}
                {tab === "list" && <TextAndList />}
                {tab === "tasks" && <Tasks />}
                {tab === "bench" && <Bench />}
                {tab === "theme" && <Showcase />}
            </GtkBox>
        </GtkApplicationWindow>
    );
}
