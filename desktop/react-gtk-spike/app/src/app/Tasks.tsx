import { ListView } from "@gtkx/components";
import * as Gtk from "@gtkx/gi/gtk";
import { GtkBox, GtkButton, GtkEntry, GtkLabel, GtkScrolledWindow } from "@gtkx/jsx/gtk";
import { memo, useEffect, useMemo, useRef, useState } from "react";
import { from, sql } from "../db/schema.ts";
import { useLiveQuery } from "../db/live.ts";
import { tasks, type Task } from "./schema.ts";
import { addTask, deleteTask, renameTask, setUi, toggleTask, useUi } from "./model.ts";

type Filter = "all" | "open" | "done";
// TASKS_PLAIN=1 renders every row in a plain box instead of GTK's virtualised list view, to
// compare with the React-on-Blitz proof, which renders all rows.
const PLAIN = !!process.env.TASKS_PLAIN;

export function Tasks() {
    // UI state in a table: the filter survives restarts and is visible to other readers.
    const filter = useUi<Filter>("tasks.filter", "all");
    let q = from(tasks).orderBy("position");
    if (filter !== "all") q = q.where("done", "=", filter === "done");
    const rows = useLiveQuery(q.build());
    const [counts] = useLiveQuery(
        sql<{ open: number; done: number }>(
            "SELECT COALESCE(SUM(done = 0), 0) AS open, COALESCE(SUM(done = 1), 0) AS done FROM tasks",
            [],
            ["tasks"],
        ),
    );
    // Fast-changing input stays in component state.
    const [draft, setDraft] = useState("");

    const submit = () => {
        const title = draft.trim();
        if (!title) return;
        addTask(title);
        setDraft("");
    };

    // Items keep identity while their row does, so ListView rebinds only changed rows.
    const listItems = useMemo(() => rows.map((t) => ({ id: String(t.id), value: t })), [rows]);

    return (
        <GtkBox orientation={Gtk.Orientation.VERTICAL} spacing={10} cssClasses={["card"]} vexpand>
            <GtkLabel cssClasses={["h2"]} halign={Gtk.Align.START}>
                Tasks
            </GtkLabel>
            <GtkBox spacing={8}>
                <GtkEntry
                    name="task-new"
                    hexpand
                    placeholderText="New task…"
                    text={draft}
                    onChanged={(e) => setDraft(e.getText())}
                    onActivate={submit}
                />
                <GtkButton name="task-add" cssClasses={["primary"]} label="Add" onClicked={submit} />
            </GtkBox>
            <GtkBox spacing={4}>
                {(["all", "open", "done"] as const).map((f) => (
                    <GtkButton
                        key={f}
                        name={`task-filter-${f}`}
                        label={f}
                        cssClasses={f === filter ? ["chip", "on"] : ["chip"]}
                        onClicked={() => setUi("tasks.filter", f)}
                    />
                ))}
                <GtkLabel cssClasses={["muted", "small"]} hexpand xalign={1}>
                    {`${counts?.open ?? 0} open · ${counts?.done ?? 0} done`}
                </GtkLabel>
            </GtkBox>
            <GtkScrolledWindow name="task-list" vexpand hscrollbarPolicy={Gtk.PolicyType.NEVER}>
                {PLAIN ? (
                    <GtkBox orientation={Gtk.Orientation.VERTICAL}>
                        {rows.map((t) => (
                            <TaskRow key={t.id} task={t} />
                        ))}
                    </GtkBox>
                ) : (
                    <ListView<Task> items={listItems} renderItem={({ item }) => <TaskRow task={item} />} />
                )}
            </GtkScrolledWindow>
        </GtkBox>
    );
}

const g = globalThis as any;

const TaskRow = memo(function TaskRow({ task }: { task: Task }) {
    const renders = useRef(0);
    renders.current += 1;
    g.__rowRenders = (g.__rowRenders ?? 0) + 1;
    const [editing, setEditing] = useState(false);
    return (
        <GtkBox spacing={8} name={`task-${task.id}`} cssClasses={task.done ? ["task", "done"] : ["task"]}>
            <GtkButton
                name={`task-${task.id}-toggle`}
                accessibleLabel={task.done ? `Mark "${task.title}" open` : `Mark "${task.title}" done`}
                cssClasses={task.done ? ["check", "on"] : ["check"]}
                label={task.done ? "✓" : ""}
                valign={Gtk.Align.CENTER}
                onClicked={() => toggleTask(task.id, !task.done)}
            />
            {editing ? (
                <TitleEditor task={task} onDone={() => setEditing(false)} />
            ) : (
                <GtkLabel name={`task-${task.id}-title`} cssClasses={["title"]} hexpand xalign={0} ellipsize={3}>
                    {task.title}
                </GtkLabel>
            )}
            <GtkLabel cssClasses={["badge"]} tooltipText="renders of this row">{`r${renders.current}`}</GtkLabel>
            <GtkButton
                name={`task-${task.id}-edit`}
                cssClasses={["ghost"]}
                label={editing ? "Done" : "Edit"}
                onClicked={() => setEditing((e) => !e)}
            />
            <GtkButton
                name={`task-${task.id}-delete`}
                cssClasses={["ghost", "danger"]}
                label="Delete"
                onClicked={() => deleteTask(task.id)}
            />
        </GtkBox>
    );
});

/** Seeded from the row once; saved back with a short delay while typing. */
function TitleEditor({ task, onDone }: { task: Task; onDone: () => void }) {
    const [text, setText] = useState(task.title);
    const ref = useRef<Gtk.Entry | null>(null);
    useEffect(() => {
        ref.current?.grabFocus();
    }, []);
    useEffect(() => {
        if (text === task.title) return;
        const t = setTimeout(() => renameTask(task.id, text), 300);
        return () => clearTimeout(t);
    }, [text]);
    return (
        <GtkEntry
            ref={ref}
            name={`task-${task.id}-input`}
            hexpand
            text={text}
            onChanged={(e) => setText(e.getText())}
            onActivate={() => {
                renameTask(task.id, text);
                onDone();
            }}
        />
    );
}
