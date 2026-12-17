// The Messages prototype: conversations in a list (each person's initials in a disc, their name,
// the last message, its time and an unread count) and the open conversation's thread as a
// template list of bubbles that opens at its end, with a field to write in at the bottom. Built
// only from the component library and our list elements, on a fixture database read through
// live queries (spec 10). Sending inserts a message through the database: the thread and the
// conversation list both follow in the same pass. A reply arrives a moment later. Opening a
// conversation marks it read. The search filters the conversations by name and by what was said.
//
// What is fake: the people and messages are the fixture database; the time is the entry's fixed
// "now" plus the time since the window opened; the other side is a timer that answers each send
// with the next of a few canned replies; nothing is sent anywhere; New Message and the details
// are not built.
import { native, TemplateList, when, type HostNode } from "@rouge-kit/react";
import { useLiveQuery } from "@rouge-kit/live-query";
import { fakeRequest, useFakeDb, useNow } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { arrowUp } from "@rouge-kit/icons";
import { IconButton, List, SearchField, TextArea, Toolbar, ToolbarSpace, ToolbarTitle, WindowContent, WindowFrame, type ListItem, type WindowLayout } from "@rouge-kit/components";
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { containsPattern } from "../files/format.ts";
import { LONG, REPLIES } from "./fixture.ts";
import { listTime, threadRecords, type ThreadMessage } from "./format.ts";
import { strings } from "./strings.ts";

export interface MessagesProps {
  /** The conversation open first (null: none). Default: the long one. */
  start?: number | null;
  width?: number;
  height?: number;
  active?: boolean;
  initialSearch?: string;
  /** A draft in the field when the window opens. */
  initialDraft?: string;
  /** How long the other side takes to answer, in milliseconds. */
  replyAfterMs?: number;
  /** The window's layout (WindowFrame): `unified` by default, `divided` to compare. */
  layout?: WindowLayout;
  /** Where the window controls sit (WindowFrame). */
  controls?: "start" | "end";
  /** A row of menus under the title bar (WindowFrame), when the menus are in the window. */
  menuBar?: ReactNode;
  testID?: string;
}

interface Conversation {
  id: number;
  name: string;
  initials: string;
  last: string;
  at: number;
  unread: number;
}

// ------------------------------------------------------------------ the thread

// Bubbles: ours on a variant of the accent, theirs on a fill; 18 pt corners, continuous; 2 pt between the
// messages of one run, 8 pt where the side changes, and a time over a message after a gap of an
// hour. A bubble is at most 420 pt wide and its text wraps. All ours.
const Item = tiwi.view`flex flex-col w-full px-4 ${{ gap: { turn: "pt-2", same: "pt-0.5" } }}`;
const Rest = tiwi.view`flex flex-col w-full ${{ last: "pb-3" }}`;
const Stamp = tiwi.text`self-center text-tertiary pt-2 pb-1`;
const Line = tiwi.view`flex flex-row w-full ${{ mine: { yes: "justify-end", no: "justify-start" } }}`;
// Ours on a variant of the accent, as the reference app draws them (the owner, D062, 2026-12-16):
// the accent at 30% in light and 60% in dark, with the primary text color.
const Bubble = tiwi.view`max-w-[420px] px-3 py-1.5 rounded-[18px] corner-continuous ${{ mine: { yes: "bg-accent/30 dark:bg-accent/60", no: "bg-fill-2" } }}`;
const BubbleText = tiwi.text`whitespace-normal text-primary`;

const STAMP_TEXT = { size: 11, lh: 14 } as const;

// ------------------------------------------------------------------ the window

const Body = tiwi.view`flex flex-row w-full h-full min-h-0`;
// Unified, the sidebar is on the window's own background, with no edge (Window.tsx).
const SidePane = tiwi.view`flex flex-col w-[280px] shrink-0 h-full ${{ layout: { divided: "bg-surface-2 border-r border-line-0", unified: "" } }}`;
const SearchBox = tiwi.view`shrink-0 px-2.5 pt-2.5 pb-2`;
const Compose = tiwi.view`flex flex-row items-end gap-2 shrink-0 px-3 py-2.5 border-t border-line-0`;
const Field = tiwi.view`grow min-w-0`;
const Empty = tiwi.view`flex flex-col grow w-full items-center justify-center`;
const EmptyText = tiwi.text`text-tertiary`;

const CONVERSATIONS_SQL = `
  SELECT c.id, p.name, p.initials,
    (SELECT body FROM messages m WHERE m.conversation = c.id ORDER BY at DESC, id DESC LIMIT 1) AS last,
    (SELECT max(at) FROM messages m WHERE m.conversation = c.id) AS at,
    (SELECT count(*) FROM messages m WHERE m.conversation = c.id AND mine = 0 AND read = 0) AS unread
  FROM conversations c JOIN people p ON p.id = c.person
  WHERE ? = '' OR p.name LIKE ? ESCAPE '\\'
    OR EXISTS (SELECT 1 FROM messages m WHERE m.conversation = c.id AND m.body LIKE ? ESCAPE '\\')
  ORDER BY at DESC, c.id`;

export function Messages({ start = LONG, width = 980, height = 640, active = true, initialSearch = "", initialDraft = "", replyAfterMs = 1500, layout = "unified", controls, menuBar, testID = "messages" }: MessagesProps) {
  const db = useFakeDb();
  const now = useNow();
  const [open, setOpen] = useState<number | null>(start);
  const [search, setSearch] = useState(initialSearch);
  const [draft, setDraft] = useState(initialDraft);
  const [typing, setTyping] = useState<number | null>(null);
  const opened = useRef(Date.now());

  const pattern = containsPattern(search);
  const conversations = useLiveQuery<Conversation>(CONVERSATIONS_SQL, [search, pattern, pattern], ["messages", "people", "conversations"]);
  const thread = useLiveQuery<ThreadMessage>(
    "SELECT id, mine, body, at FROM messages WHERE conversation = ? ORDER BY at, id",
    [open ?? 0], ["messages"],
  );
  const person = useLiveQuery<{ name: string }>(
    "SELECT p.name FROM conversations c JOIN people p ON p.id = c.person WHERE c.id = ?", [open ?? 0], ["people", "conversations"],
  )[0]?.name ?? "";

  const items = useMemo<ListItem[]>(() => conversations.map((c) => ({
    id: String(c.id), title: c.name, subtitle: c.last, accessory: listTime(c.at, now), avatar: c.initials, badge: c.unread,
    badgeLabel: strings.unread(c.unread),
  })), [conversations, now]);
  const records = useMemo(() => threadRecords(thread, now, person, strings.you), [thread, now, person]);

  // The fake clock: the entry's "now" plus the time since the window opened, never before the
  // last message.
  const clock = () => {
    const last = db.get<{ at: number | null }>("SELECT max(at) AS at FROM messages")?.at ?? 0;
    return Math.max(Math.floor(now.getTime() / 1000 + (Date.now() - opened.current) / 1000), last + 1);
  };
  const insert = (conversation: number, mine: 0 | 1, body: string, read: 0 | 1) => {
    const id = (db.get<{ id: number }>("SELECT coalesce(max(id), 0) + 1 AS id FROM messages")?.id ?? 1);
    db.run("INSERT INTO messages (id, conversation, mine, body, at, read) VALUES (?, ?, ?, ?, ?, ?)",
      [id, conversation, mine, body, clock(), read], ["messages"]);
  };

  // Opening a conversation reads it, in the same pass.
  const select = (id: number | null) => {
    setOpen(id);
    if (id != null) db.run("UPDATE messages SET read = 1 WHERE conversation = ? AND read = 0", [id], ["messages"]);
  };
  useEffect(() => { if (start != null) db.run("UPDATE messages SET read = 1 WHERE conversation = ? AND read = 0", [start], ["messages"]); }, []);

  // The other side answers each send after a moment, with the next canned reply.
  const replies = useRef({ n: 0, pending: new Set<AbortController>() });
  const state = useRef({ open });
  state.current = { open };
  useEffect(() => () => { for (const c of replies.current.pending) c.abort(); }, []);
  const send = (text: string) => {
    const body = text.trim();
    if (!body || open == null) return;
    const to = open;
    insert(to, 1, body, 1);
    setDraft("");
    setSearch("");
    setTyping(to);
    const ac = new AbortController();
    replies.current.pending.add(ac);
    const reply = REPLIES[replies.current.n++ % REPLIES.length]!;
    fakeRequest(reply, { delay: replyAfterMs, signal: ac.signal }).then((r) => {
      replies.current.pending.delete(ac);
      insert(to, 0, r, state.current.open === to ? 1 : 0);
      setTyping((t) => (t === to ? null : t));
    }, () => replies.current.pending.delete(ac));
  };

  // A message sent is shown at the end, in the frame that draws it, even from higher up. The
  // thread is rebuilt for each conversation (key), which is what puts its first frame at the
  // end: kept across conversations with show("end"), the new records' rows are measured over
  // the next frames and the end moves away from the view as they grow (offset 313 while the
  // end went 314, 323, 339, 362).
  const threadRef = useRef<HostNode>(null);
  const sent = useRef({ open, mine: -1 });
  useLayoutEffect(() => {
    const mine = thread.filter((m) => m.mine).length;
    const was = sent.current;
    sent.current = { open, mine };
    if (!threadRef.current) return;
    if (was.open === open && was.mine >= 0 && mine > was.mine && thread[thread.length - 1]?.mine) native.show(threadRef.current, "end");
  }, [thread, open]);

  const toolbar = (
    <Toolbar label={strings.appName} testID={`${testID}-toolbar`}>
      <ToolbarTitle title={person || strings.appName} subtitle={typing != null && typing === open ? strings.typing : undefined} testID={`${testID}-title`} />
      <ToolbarSpace />
    </Toolbar>
  );

  return (
    <WindowFrame title={person || strings.appName} active={active} width={width} height={height} toolbar={toolbar} layout={layout} controls={controls} menuBar={menuBar} testID={testID}>
      <Body role="none">
        <SidePane role="none" $layout={layout}>
          <SearchBox role="none"><SearchField value={search} onChange={setSearch} testID={`${testID}-search`} /></SearchBox>
          <List
            label={strings.conversations}
            items={items}
            selected={open != null ? [String(open)] : []}
            onSelectionChange={(ids) => select(ids[0] != null ? Number(ids[0]) : null)}
            accessoryPlacement="title"
            look="accent"
            emptyText={strings.noMatches}
            className="grow min-h-0"
            testID={`${testID}-list`}
          />
        </SidePane>
        <WindowContent testID={`${testID}-content`}>
          {open == null ? (
            <Empty role="status" aria-label={strings.noConversation} testID={`${testID}-empty`}><EmptyText>{strings.noConversation}</EmptyText></Empty>
          ) : (
            <TemplateList
              key={open}
              items={records}
              keyField="id"
              rowHeight={40}
              followEnd
              listRef={threadRef}
              /* In the unified card, the thread reaches the card's rounded top corner: its scroll
                 bar keeps clear of it (Window.tsx, useInWindowCard). */
              className={layout === "unified" ? "grow min-h-0 w-full scroll-bar-inset-t-[1.5px]" : "grow min-h-0 w-full"}
              testID={`${testID}-thread`}
              row={(m) => (
                <Item role="listitem" aria-label={m.label} testID={`${testID}-m-${m.id}`} $gap={m.gap.is("turn", "same")}>
                  <Rest role="none" $last={m.last}>
                    {when(m.hasStamp, <Stamp style={STAMP_TEXT}>{m.stamp}</Stamp>)}
                    <Line role="none" $mine={m.mine.is("yes", "no")}>
                      <Bubble role="none" $mine={m.mine.is("yes", "no")}>
                        <BubbleText>{m.body}</BubbleText>
                      </Bubble>
                    </Line>
                  </Rest>
                </Item>
              )}
            />
          )}
          <Compose role="none">
            <Field role="none">
              <TextArea grow returnSubmits label={strings.message} placeholder={strings.message} value={draft} onChange={setDraft} onSubmit={send}
                disabled={open == null} autoFocus testID={`${testID}-field`} />
            </Field>
            <IconButton icon={arrowUp} label={strings.send} variant="primary" round disabled={!draft.trim() || open == null}
              onPress={() => send(draft)} testID={`${testID}-send`} />
          </Compose>
        </WindowContent>
      </Body>
    </WindowFrame>
  );
}
