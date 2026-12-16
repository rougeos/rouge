// Template lists (kit/docs/lists.md): three rows written once in TSX and built by the core for
// every record, with no JavaScript while scrolling. Fake data: 2,000 records per list.
import { entry } from "@rouge-kit/canvas";
import { Icon } from "@rouge-kit/components";
import { file, folder, star } from "@rouge-kit/icons";
import { TemplateList, plural, when } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useState } from "react";

const NOW = Date.UTC(2026, 11, 15, 12, 0);
const NAMES = ["Quarterly report", "notes", "IMG_2041", "budget", "Invoice 118", "design review", "build log", "archive"];
const EXT = ["pdf", "txt", "heic", "numbers", "pdf", "key", "log", "zip"];
const PEOPLE = ["Ada Byron", "Grace Hopper", "Alan Kay", "Barbara Liskov", "Ken Thompson", "Radia Perlman"];

type File = { id: number; name: string; kind: "folder" | "file"; size: number; modified: number; items: number; starred: boolean };
const files: File[] = Array.from({ length: 2000 }, (_, i) => {
  const folder = i % 7 === 0;
  return { id: i + 1, name: folder ? `Folder ${i + 1}` : `${NAMES[i % 8]} ${i + 1}.${EXT[i % 8]}`, kind: folder ? "folder" : "file",
    size: (i * 7919 * 1031) % 90_000_000, modified: NOW - ((i * 3_600_000 * 7) % (90 * 86_400_000)), items: (i * 13) % 40, starred: i % 5 === 2 };
});

type Message = { id: number; from: string; initials: string; hue: "a" | "b" | "c"; subject: string; preview: string; at: number; unread: boolean };
const messages: Message[] = Array.from({ length: 2000 }, (_, i) => {
  const from = PEOPLE[i % PEOPLE.length]!;
  return { id: i + 1, from, initials: from.split(" ").map((w) => w[0]).join(""), hue: (["a", "b", "c"] as const)[i % 3]!,
    subject: `Re: ${NAMES[(i * 5) % 8]} (${i + 1})`, preview: "Here is where we landed after the call; two things are still open.",
    at: NOW - i * 37 * 60_000, unread: i % 4 === 0 };
});

type Task = { id: number; title: string; done: boolean };
const initialTasks: Task[] = Array.from({ length: 2000 }, (_, i) => ({ id: i + 1, title: `Task ${i + 1}: ${NAMES[i % 8]}`, done: i % 3 === 0 }));

// ------------------------------------------------------------------ a file row: icon, name, size, date

const FileRow = tiwi.view`flex flex-row items-center gap-2 h-7 px-3`;
// The icon chosen by the record's kind: the component runs once per kind, and the template binds
// the glyph and its fill to the field.
const KindIcon = ({ kind }: { kind: "folder" | "file" }) =>
  kind === "folder" ? <Icon icon={folder} filled className="text-accent" /> : <Icon icon={file} className="text-tertiary" />;
const Name = tiwi.text`text-xs text-primary grow truncate`;
const Meta = tiwi.text`text-xs text-tertiary w-20`;

export const Files = entry("Template list: files", () => (
  <TemplateList items={files} keyField="id" rowHeight={28} testID="files" className="w-full h-full rounded-lg bg-surface"
    row={(f) => (
      <FileRow testID={`file-${f.id}`} role="listitem" aria-label={f.name} onPress={() => console.log("open", f.id)}>
        <KindIcon kind={f.kind.is("folder", "file")} />
        <Name>{f.name}</Name>
        {/* A glyph's fill bound to a field directly. */}
        <icon glyph={star} filled={f.starred} stroke={1.75} style={{ w: 14, h: 14, shrink: 0 }} className="text-amber-400" />

        {when(f.kind.eq("file"), <Meta>{f.size.format("bytes")}</Meta>)}
        {when(f.kind.eq("folder"), <Meta>{plural(f.items, { one: "# item", other: "# items" })}</Meta>)}
        <Meta>{f.modified.format("date")}</Meta>
      </FileRow>
    )} />
), { group: "Lists", size: [560, 320] });

// ------------------------------------------------------------------ a message row: avatar, two lines, unread dot

const MessageRow = tiwi.view`flex flex-row items-center gap-3 h-14 px-3`;
const Avatar = tiwi.view`w-9 h-9 rounded-full items-center justify-center ${{ hue: { a: "bg-accent", b: "bg-fill-4", c: "bg-fill-3" } }}`;
const Initials = tiwi.text`text-xs font-semibold text-primary`;
const Lines = tiwi.view`flex flex-col grow min-w-0`;
const From = tiwi.text`text-xs text-primary truncate ${{ unread: "font-semibold" }}`;
const Preview = tiwi.text`text-xs text-tertiary truncate`;
const When = tiwi.text`text-xs text-tertiary`;
const Dot = tiwi.view`w-2 h-2 rounded-full bg-accent`;

export const Messages = entry("Template list: messages", () => (
  <TemplateList items={messages} keyField="id" rowHeight={56} testID="messages" className="w-full h-full rounded-lg bg-surface"
    row={(m) => (
      <MessageRow testID={`message-${m.id}`} role="listitem" aria-label={`${m.from}: ${m.subject}`} onPress={() => console.log("read", m.id)}>
        <Avatar $hue={m.hue.is("a", "b", "c")}><Initials>{m.initials}</Initials></Avatar>
        <Lines>
          <From $unread={m.unread}>{m.from}</From>
          <Preview>{`${m.subject} - ${m.preview}`}</Preview>
        </Lines>
        <When>{m.at.format("relative")}</When>
        {when(m.unread, <Dot />)}
      </MessageRow>
    )} />
), { group: "Lists", size: [560, 320] });

// ------------------------------------------------------------------ a checkbox row with a delete button

// Rows do not react to the pointer, and nothing appears only on hover (macOS; owner, 2026-12-15).
const TaskRow = tiwi.view`flex flex-row items-center gap-2 h-8 px-3`;
const Box = tiwi.view`w-4 h-4 rounded-sm ${{ done: { yes: "bg-accent", no: "bg-fill-2" } }}`;
const Title = tiwi.text`text-xs grow truncate ${{ done: { yes: "text-tertiary", no: "text-primary" } }}`;
// A small button on the control scale (22 pt, radius 8), always visible. A text label: a
// template row holds views and texts only, so it cannot carry an icon yet.
const Delete = tiwi.view`h-5.5 px-1.5 rounded-lg corner-continuous items-center justify-center bg-fill-2 active:bg-fill-4`;

function TaskList() {
  const [tasks, setTasks] = useState(initialTasks);
  return (
    <TemplateList items={tasks} keyField="id" rowHeight={32} testID="tasks" className="w-full h-full rounded-lg bg-surface"
      row={(t) => (
        <TaskRow testID={`task-${t.id}`} role="listitem" aria-label={t.title}>
          <Box testID={`task-${t.id}-check`} role="checkbox" aria-checked={t.done} aria-label={t.title} $done={t.done.map({ true: "yes", false: "no" })}
            onPress={() => { const id = t.id; setTasks((ts) => ts.map((x) => (x.id === id ? { ...x, done: !x.done } : x))); }} />
          <Title $done={t.done.map({ true: "yes", false: "no" })}>{t.title}</Title>
          <Delete testID={`task-${t.id}-delete`} role="button" aria-label="Delete"
            onPress={() => { const id = t.id; setTasks((ts) => ts.filter((x) => x.id !== id)); }}>
            <text className="text-xs text-primary">Delete</text>
          </Delete>
        </TaskRow>
      )} />
  );
}

export const Tasks = entry("Template list: tasks", () => <TaskList />, { group: "Lists", size: [560, 320] });

