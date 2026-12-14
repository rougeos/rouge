import * as Gtk from "@gtkx/gi/gtk";
import { GtkBox, GtkButton, GtkEntry, GtkLabel, GtkScrolledWindow } from "@gtkx/jsx/gtk";
import { useState } from "react";

// The React-on-Blitz proof's list, plus emoji and more scripts.
const FRUITS = [
    "Apple", "Apricot", "Banana", "Blackberry", "Blueberry", "Cherry", "Clementine", "Coconut",
    "Date", "Dragon fruit", "Fig", "Grape", "Grapefruit", "Guava", "Kiwi", "Lemon", "Lime",
    "Lychee", "Mango", "Melon", "Nectarine", "Orange", "Papaya", "Passion fruit", "Peach",
    "Pear", "Pineapple", "Plum", "Pomegranate", "Raspberry", "Strawberry", "Watermelon",
    "تفاح (apple)", "שזיף (plum)", "苹果 (apple)", "りんご (apple)", "사과 (apple)",
    "🍎 🍐 🍊 emoji", "👩🏽‍🌾 farmer, ZWJ sequence", "مانجو mango, mixed direction",
];

export function TextAndList() {
    const [filter, setFilter] = useState("");
    const [picked, setPicked] = useState<string | null>(null);
    const shown = FRUITS.filter((f) => f.toLowerCase().includes(filter.toLowerCase()));
    return (
        <GtkBox orientation={Gtk.Orientation.VERTICAL} spacing={10} cssClasses={["card"]} vexpand>
            <GtkLabel cssClasses={["h2"]} halign={Gtk.Align.START}>
                Text field and scrolling list
            </GtkLabel>
            <GtkEntry
                name="fruit-filter"
                placeholderText="Filter fruit…"
                text={filter}
                onChanged={(e) => setFilter(e.getText())}
            />
            <GtkLabel cssClasses={["muted"]} halign={Gtk.Align.START}>
                {`${shown.length} of ${FRUITS.length} shown${picked ? ` · picked ${picked}` : ""}`}
            </GtkLabel>
            <GtkScrolledWindow name="fruit-list" vexpand hscrollbarPolicy={Gtk.PolicyType.NEVER}>
                <GtkBox orientation={Gtk.Orientation.VERTICAL}>
                    {shown.map((f) => (
                        <GtkButton
                            key={f}
                            name={`fruit-${FRUITS.indexOf(f)}`}
                            cssClasses={f === picked ? ["listrow", "selected"] : ["listrow"]}
                            onClicked={() => setPicked(f)}
                        >
                            <GtkLabel label={f} xalign={0} />
                        </GtkButton>
                    ))}
                </GtkBox>
            </GtkScrolledWindow>
        </GtkBox>
    );
}
