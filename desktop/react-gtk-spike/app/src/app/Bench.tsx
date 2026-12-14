import { ListView } from "@gtkx/components";
import * as Gtk from "@gtkx/gi/gtk";
import { GtkBox, GtkButton, GtkLabel, GtkScrolledWindow } from "@gtkx/jsx/gtk";
import { memo, useMemo } from "react";
import { from } from "../db/schema.ts";
import { getDb, useLiveQuery } from "../db/live.ts";
import { items } from "./schema.ts";

type Item = typeof items.$row;
const g = globalThis as any;

/** The 1,000-row list, on GTK's virtualised list view (Gtk.ListView through @gtkx/components). */
export function Bench() {
    const rows = useLiveQuery(from(items).orderBy("id").build());
    const listItems = useMemo(() => rows.map((r) => ({ id: String(r.id), value: r })), [rows]);
    const fill = () =>
        getDb().transaction(() => {
            getDb().raw.exec("DELETE FROM items");
            for (let i = 1; i <= 1000; i++) getDb().insert(items, { id: i, label: `Row number ${i}`, n: i });
        });
    return (
        <GtkBox orientation={Gtk.Orientation.VERTICAL} spacing={10} cssClasses={["card"]} vexpand>
            <GtkBox spacing={8}>
                <GtkLabel cssClasses={["h2"]} hexpand xalign={0}>
                    {`${rows.length} rows`}
                </GtkLabel>
                <GtkButton name="bench-fill" label="Fill 1,000" onClicked={fill} />
                <GtkButton
                    name="bench-bump"
                    label="Change row 1"
                    onClicked={() => getDb().update(items, 1, { n: Math.floor(Math.random() * 1e6) })}
                />
            </GtkBox>
            <GtkScrolledWindow name="bench-list" vexpand hscrollbarPolicy={Gtk.PolicyType.NEVER}>
                <ListView<Item> items={listItems} renderItem={({ item }) => <ItemRow item={item} />} />
            </GtkScrolledWindow>
        </GtkBox>
    );
}

const ItemRow = memo(function ItemRow({ item }: { item: Item }) {
    g.__itemRenders = (g.__itemRenders ?? 0) + 1;
    return (
        <GtkBox spacing={8}>
            <GtkLabel hexpand xalign={0}>
                {item.label}
            </GtkLabel>
            <GtkLabel cssClasses={["muted"]}>{String(item.n)}</GtkLabel>
        </GtkBox>
    );
});
