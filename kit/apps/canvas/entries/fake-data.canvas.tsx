// The canvas's fake data helpers, shown: a fixture database with live queries, fake time, and
// fake requests in their loading, done and error states.
import { entry, later, useFakeDb, useFakeRequest, useNow } from "@rouge-kit/canvas";
import { useLiveQuery } from "@rouge-kit/live-query";

const FIXTURE = `
  CREATE TABLE notes (id INTEGER PRIMARY KEY, title TEXT NOT NULL, minutes_ago INTEGER NOT NULL);
  INSERT INTO notes (title, minutes_ago) VALUES ('Call back the landlord', 3), ('Review the canvas', 42), ('Water the plants', 300);
`;

function ago(now: Date, minutes: number) {
  const t = later(now, { minutes: -minutes });
  const m = Math.round((now.getTime() - t.getTime()) / 60000);
  return m < 60 ? `${m} min ago` : `${Math.round(m / 60)} h ago`;
}

function Notes() {
  const db = useFakeDb();
  const now = useNow();
  const rows = useLiveQuery<{ id: number; title: string; minutes_ago: number }>("SELECT id, title, minutes_ago FROM notes ORDER BY minutes_ago", [], ["notes"]);
  return (
    <view className="flex flex-col gap-2 w-80">
      {rows.map((r) => (
        <view key={r.id} testID={`note-${r.id}`} className="flex flex-row items-center h-7 px-2 rounded-md bg-fill-1">
          <text className="text-xs text-primary grow truncate">{r.title}</text>
          <text className="text-xs text-tertiary">{ago(now, r.minutes_ago)}</text>
        </view>
      ))}
      <view testID="note-add" role="button" aria-label="Add a note" onPress={() => db.run("INSERT INTO notes (title, minutes_ago) VALUES (?, 0)", [`Note ${rows.length + 1}`], ["notes"])}
        className="flex items-center justify-center h-[26px] px-2 rounded-lg bg-fill-2 active:bg-fill-4">
        <text className="text-xs text-primary">Add a note</text>
      </view>
      <text className="text-xs text-tertiary">{`Now is fixed at ${now.toISOString().slice(0, 16).replace("T", " ")} UTC`}</text>
    </view>
  );
}

export const Database = entry("A fixture database and fake time", () => <Notes />, {
  group: "Canvas/Fake data",
  size: [480, 300],
  db: FIXTURE,
  now: "2026-03-02T08:15:00Z",
});

function Request({ label, delay, fail }: { label: string; delay?: number; fail?: string }) {
  const r = useFakeRequest(() => ["Inbox", "Drafts", "Sent"], { delay, fail });
  return (
    <view className="flex flex-col gap-1.5 w-44 p-3 rounded-xl bg-surface-1 border border-line-0">
      <text className="text-xs text-tertiary">{label}</text>
      {r.status === "loading" ? <text className="text-xs text-secondary">Loading…</text> : null}
      {r.status === "done" ? r.data.map((d) => <text key={d} className="text-xs text-primary">{d}</text>) : null}
      {r.status === "error" ? (
        <view className="flex flex-col gap-1.5">
          <text className="text-xs text-danger">{r.error.message}</text>
          <view role="button" aria-label="Retry" onPress={r.retry} className="flex items-center justify-center h-6 rounded-md bg-fill-2 active:bg-fill-4">
            <text className="text-xs text-primary">Retry</text>
          </view>
        </view>
      ) : null}
    </view>
  );
}

export const Requests = entry("Requests: loading, done, failed", () => (
  <view className="flex flex-row gap-4">
    <Request label="Never settles" delay={Infinity} />
    <Request label="Settles after 1.2 s" delay={1200} />
    <Request label="Fails after 0.8 s" delay={800} fail="The server did not answer" />
  </view>
), { group: "Canvas/Fake data", size: [640, 220], background: "sunken" });
