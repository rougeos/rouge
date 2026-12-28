// The canvas's fake data helpers, shown: a fixture database with live queries, fake time, and
// fake requests in their loading, done and error states.
import type { FC } from "react";
import { entry, later, useFakeDb, useFakeRequest, useNow } from "@rouge-kit/canvas";
import { useLiveQuery } from "@rouge-kit/live-query";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const FIXTURE = `
  CREATE TABLE notes (id INTEGER PRIMARY KEY, title TEXT NOT NULL, minutes_ago INTEGER NOT NULL);
  INSERT INTO notes (title, minutes_ago) VALUES ('Call back the landlord', 3), ('Review the canvas', 42), ('Water the plants', 300);
`;

function ago(now: Date, minutes: number) {
  const t = later(now, { minutes: -minutes });
  const m = Math.round((now.getTime() - t.getTime()) / 60000);
  return m < 60 ? `${m} min ago` : `${Math.round(m / 60)} h ago`;
}

//
// Props.
//

interface RequestProps {
  readonly label: string;
  readonly delay?: number;
  readonly fail?: string;
}

//
// Style.
//

const NoteList = tiwi.view`
  flex
  flex-col
  gap-2
  w-80
`;

const NoteRow = tiwi.view`
  flex
  flex-row
  items-center
  h-7
  px-2
  rounded-md
  bg-fill-1
`;

const NoteTitle = tiwi.text`
  text-xs
  text-primary
  grow
  truncate
`;

const Faint = tiwi.text`
  text-xs
  text-secondary
`;

const Plain = tiwi.text`
  text-xs
  text-primary
`;

const Quiet = tiwi.text`
  text-xs
  text-secondary
`;

const Failure = tiwi.text`
  text-xs
  text-danger
`;

const AddButton = tiwi.view`
  flex
  items-center
  justify-center
  h-[26px]
  px-2
  rounded-lg
  bg-fill-2
  active:bg-fill-4
`;

const Card = tiwi.view`
  flex
  flex-col
  gap-1.5
  w-44
  p-3
  rounded-xl
  bg-surface-1
  border
  border-line-0
`;

const FailureBox = tiwi.view`
  flex
  flex-col
  gap-1.5
`;

const RetryButton = tiwi.view`
  flex
  items-center
  justify-center
  h-6
  rounded-md
  bg-fill-2
  active:bg-fill-4
`;

const Cards = tiwi.view`
  flex
  flex-row
  gap-4
`;

//
// Component.
//

const Notes: FC = () => {
  const db = useFakeDb();
  const now = useNow();
  const rows = useLiveQuery<{ id: number; title: string; minutes_ago: number }>("SELECT id, title, minutes_ago FROM notes ORDER BY minutes_ago", [], ["notes"]);
  return (
    <NoteList>
      {rows.map((r) => (
        <NoteRow key={r.id} testID={`note-${r.id}`}>
          <NoteTitle>{r.title}</NoteTitle>
          <Faint>{ago(now, r.minutes_ago)}</Faint>
        </NoteRow>
      ))}
      <AddButton testID="note-add" role="button" aria-label="Add a note" onPress={() => db.run("INSERT INTO notes (title, minutes_ago) VALUES (?, 0)", [`Note ${rows.length + 1}`], ["notes"])}>
        <Plain>Add a note</Plain>
      </AddButton>
      <Faint>{`Now is fixed at ${now.toISOString().slice(0, 16).replace("T", " ")} UTC`}</Faint>
    </NoteList>
  );
};

const Request: FC<RequestProps> = props => {
  const { label, delay, fail } = props;
  const r = useFakeRequest(() => ["Inbox", "Drafts", "Sent"], { delay, fail });
  return (
    <Card>
      <Faint>{label}</Faint>
      {r.status === "loading" ? <Quiet>Loading…</Quiet> : null}
      {r.status === "done" ? r.data.map((d) => <Plain key={d}>{d}</Plain>) : null}
      {r.status === "error" ? (
        <FailureBox>
          <Failure>{r.error.message}</Failure>
          <RetryButton role="button" aria-label="Retry" onPress={r.retry}>
            <Plain>Retry</Plain>
          </RetryButton>
        </FailureBox>
      ) : null}
    </Card>
  );
};

//
// Entries.
//

export const Database = entry("A fixture database and fake time", () => <Notes />, {
  group: "Lab/Canvas fakes",
  size: [480, 300],
  db: FIXTURE,
  now: "2026-03-02T08:15:00Z",
});

export const Requests = entry("Requests: loading, done, failed", () => (
  <Cards>
    <Request label="Never settles" delay={Infinity} />
    <Request label="Settles after 1.2 s" delay={1200} />
    <Request label="Fails after 0.8 s" delay={800} fail="The server did not answer" />
  </Cards>
), { group: "Lab/Canvas fakes", size: [640, 220], background: "sunken" });
