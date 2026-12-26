// The Messages prototype: conversations in a list (each person's initials in a disc, their name,
// the last message, its time and an unread count) and the open conversation's thread as a
// template list of bubbles that opens at its end, with a field to write in at the bottom. In the
// unified layout the thread runs to the window's top, under a translucent header that carries
// the open conversation's name (T128). Built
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
import { phoneCall, squarePen, video } from "@rouge-kit/icons";
import { CommandWindow, useCommandRegistry, type CommandRegistry } from "@rouge-kit/commands";
import { barMetrics, IconButton, List, SearchField, Toolbar, ToolbarSpace, ToolbarTitle, TOOLBAR_INSET, useMetrics, WindowContent, WindowFrame, type ListItem, type WindowLayout } from "@rouge-kit/components";
import { useContext, useEffect, useLayoutEffect, useMemo, useRef, useState, type FC, type ReactNode } from "react";
import { MESSAGES_KEYMAP, MESSAGES_MENUS } from "./commands.ts";
import { Composer } from "./composer.tsx";
import { containsPattern } from "../files/format.ts";
import { LONG, REPLIES } from "./fixture.ts";
import { listTime, threadRecords, type ThreadMessage, type ThreadRecord } from "./format.ts";
import { strings } from "./strings.ts";
import { ActionsHeader, type HeaderAction } from "../header-navigation/actionsHeader.tsx";
import { ToolbarHeader } from "../header-navigation/toolbarHeader.tsx";
import { contentInShape, lookInShape, shapeMetrics, type HeaderPreview } from "../header-navigation/windowShape.ts";
import { Frost } from "../frost.ts";

//
// Types.
//

interface Conversation {
  readonly id: number;
  readonly name: string;
  readonly initials: string;
  readonly last: string;
  readonly at: number;
  readonly unread: number;
}

//
// Constants.
//

const STAMP_TEXT = { size: 11, lh: 14 } as const;

/** The two buttons of the previewed header (`headerPreview`): examples, they do nothing. */
const HEADER_ACTIONS: readonly HeaderAction[] = [
  { id: "call", label: strings.call, icon: phoneCall },
  { id: "video", label: strings.videoCall, icon: video },
];

const CONVERSATIONS_SQL = `
  SELECT c.id, p.name, p.initials,
    (SELECT body FROM messages m WHERE m.conversation = c.id ORDER BY at DESC, id DESC LIMIT 1) AS last,
    (SELECT max(at) FROM messages m WHERE m.conversation = c.id) AS at,
    (SELECT count(*) FROM messages m WHERE m.conversation = c.id AND mine = 0 AND read = 0) AS unread
  FROM conversations c JOIN people p ON p.id = c.person
  WHERE ? = '' OR p.name LIKE ? ESCAPE '\\'
    OR EXISTS (SELECT 1 FROM messages m WHERE m.conversation = c.id AND m.body LIKE ? ESCAPE '\\')
  ORDER BY at DESC, c.id`;

//
// Props.
//

export interface MessagesProps {
  /** The conversation open first (null: none). Default: the long one. */
  readonly start?: number | null;
  readonly width?: number;
  readonly height?: number;
  readonly isActive?: boolean;
  /** The prototype in a window of its own (main.tsx): the frame fills the window, with the
   *  window's own controls (WindowFrame's `isAppWindow`); `width` and `height` are not used. */
  readonly isAppWindow?: boolean;
  readonly initialSearch?: string;
  /** A draft in the field when the window opens. */
  readonly initialDraft?: string;
  /** How long the other side takes to answer, in milliseconds. */
  readonly replyAfterMs?: number;
  /** The window's layout (WindowFrame): `unified` by default, `divided` to compare. */
  readonly layout?: WindowLayout;
  /** Where the window controls sit (WindowFrame). */
  readonly controls?: "start" | "end";
  /** T545's design round: the name in the header Settings' pages have, with two buttons at its end, in
   *  place of the header below, and the window's shape around it. Unified only. */
  readonly headerPreview?: HeaderPreview;
  /** A row of menus under the title bar (WindowFrame), when the menus are in the window. */
  readonly menuBar?: ReactNode;
  /** The window's commands, when the caller draws their menus too (the desktop prototype's menu
   *  bar); made here otherwise (commands.ts). */
  readonly registry?: CommandRegistry;
  readonly testID?: string;
}

//
// Style.
//

// Bubbles: ours on a variant of the accent, theirs on a fill; 18 pt corners, continuous; 2 pt between the
// messages of one run, 8 pt where the side changes, and a time over a message after a gap of an
// hour. A bubble is at most 420 pt wide, narrower in a narrow window, and its text wraps. All ours.
const Item = tiwi.view`
  flex
  flex-col
  w-full
  px-4

  ${{
    gap: {
      turn: "pt-2",
      same: "pt-0.5",
    },
  }}
`;

const Rest = tiwi.view`
  flex
  flex-col
  w-full
`;

const Stamp = tiwi.text`
  self-center
  text-tertiary
  pt-2
  pb-1
`;

const Line = tiwi.view`
  flex
  flex-row
  w-full

  ${{
    mine: {
      yes: "justify-end",
      no: "justify-start",
    },
  }}
`;

// Ours on a variant of the accent, as the reference app draws them (the owner, D062, 2026-12-16):
// the accent at 30% in light and 60% in dark, with the primary text color.
const Bubble = tiwi.view`
  max-w-[420px]
  min-w-0
  shrink
  px-3
  py-1.5
  rounded-[18px]
  corner-continuous

  ${{
    mine: {
      yes: `
        bg-accent/30
        dark:bg-accent/60
      `,
      no: "bg-fill-2",
    },
  }}
`;

const BubbleText = tiwi.text`
  whitespace-normal
  text-primary
`;

// The thread. Content insets: unified, the header's height at the top (the thread starts under it
// and scrolls under it; the scroll bar starts there too); 12 pt at the bottom, above the field,
// for the newest message. The top inset is the header's height, 28 pt (the lights' centre, 22,
// less the card's inset, 8, twice); the check messages.first-message-below-header holds the two
// together.
const Thread = tiwi(TemplateList<ThreadRecord>)`
  grow
  min-h-0
  w-full
  pb-3

  ${{
    inset: {
      header: "pt-[28px]",
      none: "",
    },
  }}
`;

const Body = tiwi.view`
  flex
  flex-row
  w-full
  h-full
  min-h-0
`;

// Unified, the sidebar is on the window's own background, with no edge (windowFrame.tsx).
const SidePane = tiwi.view`
  flex
  flex-col
  w-[280px]
  shrink-0
  h-full

  ${{
    layout: {
      divided: `
        bg-surface-2
        border-e
        border-line-0
      `,
      unified: "",
    },
  }}
`;

// Under the New Message button (owner, T163: "the same spacing under the button before the bar
// that we have above the button"), the field starts at the side pane's top, the bar's bottom:
// the button is centred in the bar, so the space under it to the field is the space above it to
// the window's top (8 pt, the toolbar inset, with the large controls in the 44 pt bar). Under the
// bar alone (no button: the divided layout, or the menu row), as before.
const SearchBox = tiwi.view`
  shrink-0
  px-2.5
  pb-2

  ${{
    under: { bar: "pt-2.5", compose: "pt-0" },
    $defaultVariants: { under: "bar" },
  }}
`;
const Conversations = tiwi(List)`
  grow
  min-h-0
`;

// New Message (owner, T153: "Top right of the sidebar, aligned with the traffic light buttons"):
// a row drawn up over the bar's stretch above the side pane (a negative top margin of the bar's
// height, set in the component, so it takes no room), its button centred on the bar's centre
// line, the lights' line, and its end edge at the side pane's content inset (px-2.5, as the
// search field's below). The toolbar's icon button at the toolbar's size (large, 28 pt), as the
// icon buttons in Files' bar.
const ComposeRow = tiwi.view`
  flex
  flex-row
  items-center
  justify-end
  shrink-0
  px-2.5
`;

const Empty = tiwi.view`
  flex
  flex-col
  grow
  w-full
  items-center
  justify-center
`;

const EmptyText = tiwi.text`
  text-tertiary
`;

// Unified: the content runs to the window's top. The window frame keeps its bar (the window's
// lights, over the sidebar: 44 pt, the toolbar's large controls and the toolbar inset above and
// below, barMetrics); the content's column is drawn over the bar's place (a negative top margin
// of the bar's height, set in the component), so the card starts at the toolbar inset (8 pt)
// below the window's top edge, as it is 8 pt in from the end and the bottom, its corner
// concentric with the window's. Built here: WindowFrame has no layout in which the content takes
// the bar's place (what it would need is in T128's log).
const Column = tiwi.view`
  flex
  flex-col
  grow
  min-w-0
  pt-2
`;

// The header over the thread's top: from the card's top, as tall as puts its centre on the bar's
// centre line, the line of the window's lights and the New Message button (owner, T163: "align
// the text (name) in the header with the button (and window controls)"): twice the lights'
// centre less the card's inset above it, 28 pt with the 44 pt bar (set in the component). Its material is the card's own colour at 80% over a 12 pt backdrop blur (window-content at
// 80%; design/tokens.md), with no line under it: with nothing beneath, it is the card's colour
// exactly (white in light, #040404 in dark, T061); with
// messages scrolled under it, their shapes show through, blurred (owner, T150). It does not
// follow the window's material. The name at the start, vertically centred in the header, 16 pt
// in: the thread's own inset (Item's px-4), so it lines up with the incoming bubbles' start edge.
// The thread's top content inset is the header's height (the thread's `header` inset), so the first message
// starts below it, and the scroll bar starts there too (it follows the content inset).
const Header = tiwi.view`
  absolute
  top-0
  inset-x-0
  flex
  flex-row
  items-center
  justify-start
  px-4
  bg-window-content/80

  ${{
    frosted: "backdrop-blur-[12px]",
  }}
`;

const HeaderTitle = tiwi.text`
  text-xs
  font-semibold
  text-primary
  truncate
  min-w-0
  inactive:text-tertiary
`;

//
// Component.
//

export const Messages: FC<MessagesProps> = props => {
  const {
    start = LONG, width = 980, height = 640, isActive = true, isAppWindow, initialSearch = "", initialDraft = "", replyAfterMs = 1500, layout = "unified",
    controls, headerPreview, menuBar, registry, testID = "messages",
  } = props;
  const isFrosted = useContext(Frost);
  const db = useFakeDb();
  const now = useNow();
  const [open, setOpen] = useState<number | null>(start);
  const [search, setSearch] = useState(initialSearch);
  const [draft, setDraft] = useState(initialDraft);
  const [typing, setTyping] = useState<number | null>(null);
  const opened = useRef(Date.now());
  const ownRegistry = useCommandRegistry(MESSAGES_KEYMAP, MESSAGES_MENUS);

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

  const isUnified = layout === "unified";
  // The bar's height, as WindowFrame sets it for its default toolbar size (large).
  const standardBar = barMetrics(useMetrics("large").height);
  const headerLook = isUnified && headerPreview ? lookInShape(headerPreview) : undefined;
  const shape = headerPreview && headerLook ? shapeMetrics(headerPreview, headerLook) : undefined;
  const bar = shape?.bar ?? standardBar;
  const headerToolbar = headerLook && headerPreview?.shape === "toolbar" ? headerPreview.toolbar : undefined;

  // Unified, the bar holds the window's lights only (an empty toolbar keeps it a toolbar's
  // height); the name is in the content's header. Divided, as before: the toolbar's title.
  const toolbar = isUnified ? <view role="none" /> : (
    <Toolbar label={strings.appName} testID={`${testID}-toolbar`}>
      <ToolbarTitle title={person || strings.appName} subtitle={typing != null && typing === open ? strings.typing : undefined} testID={`${testID}-title`} />
      <ToolbarSpace />
    </Toolbar>
  );

  // To the top only where the bar is right above the content: a row of menus under the bar (the
  // desktop prototype's other layout) keeps the content under it.
  // The New Message button shows where the lights' row is right above the side pane.
  const hasCompose = isUnified && !menuBar;
  const wrap = (content: ReactNode, header: ReactNode) => (isUnified && !menuBar ? <Column role="none" style={{ mt: -bar.height, ...(shape ? { pt: shape.inset } : {}) }}>{content}{header}</Column> : content);

  return (
    <CommandWindow registry={registry ?? ownRegistry} isActive={isActive}>
      <WindowFrame title={person || strings.appName} isActive={isActive} isAppWindow={isAppWindow} width={width} height={height} toolbar={toolbar} layout={layout} controls={controls} menuBar={menuBar} barPreview={shape?.bar} chromePreview={shape && headerPreview?.shape === "full" ? "no-card" : undefined} testID={testID}>
        <Body role="none">
          <SidePane role="none" $layout={layout}>
            {hasCompose ? (
              <ComposeRow role="none" style={{ mt: -bar.height, h: bar.height }}>
                {/* New Message is not built yet: the button is there, and does nothing (the entry's note). */}
                <IconButton icon={squarePen} label={strings.newMessage} size="large" testID={`${testID}-compose`} />
              </ComposeRow>
            ) : null}
            {/* The large search field (owner, T158: "use the large textbox for search"). */}
            {headerToolbar?.searchAt === "toolbar" ? null : (
              <SearchBox role="none" $under={hasCompose ? "compose" : "bar"}><SearchField value={search} onChange={setSearch} size="large" testID={`${testID}-search`} /></SearchBox>
            )}
            <Conversations
              label={strings.conversations}
              items={items}
              selected={open != null ? [String(open)] : []}
              onSelectionChange={(ids) => select(ids[0] != null ? Number(ids[0]) : null)}
              accessoryPlacement="title"
              look="accent"
              isInSidebar
              emptyText={strings.noMatches}
              testID={`${testID}-list`}
            />
          </SidePane>
          {wrap(
          <WindowContent testID={`${testID}-content`}>
            {open == null ? (
              <Empty role="status" aria-label={strings.noConversation} testID={`${testID}-empty`}><EmptyText>{strings.noConversation}</EmptyText></Empty>
            ) : (
              <Thread
                key={open}
                items={records}
                keyField="id"
                rowHeight={40}
                shouldFollowEnd
                listRef={threadRef}
                $inset={isUnified && !headerToolbar ? "header" : "none"}
                style={headerPreview && headerLook ? contentInShape(headerPreview, headerLook) : undefined}
                testID={`${testID}-thread`}
                row={(m) => (
                  <Item role="listitem" aria-label={m.label} testID={`${testID}-m-${m.id}`} $gap={m.gap.is("turn", "same")}>
                    <Rest role="none">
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
            {headerToolbar ? null : headerLook ? (
              person ? <ActionsHeader look={headerLook} title={person} actions={HEADER_ACTIONS} testID={`${testID}-header`} /> : null
            ) : isUnified ? (
              <Header $frosted={isFrosted} role="none" testID={`${testID}-header`} style={{ h: 2 * (bar.lightCentre - TOOLBAR_INSET) }}>
                {person ? <HeaderTitle role="heading" testID={`${testID}-header-title`}>{person}</HeaderTitle> : null}
              </Header>
            ) : null}
            <Composer draft={draft} isDisabled={open == null} testID={testID} onChange={setDraft} onSend={send} />
          </WindowContent>,
          headerLook && headerToolbar ? (
            <ToolbarHeader look={headerLook} toolbar={headerToolbar} way={null} title={person} isTitleInPage={false}
              actions={headerToolbar.hasActions ? HEADER_ACTIONS : []}
              search={headerToolbar.searchAt === "toolbar" ? { label: strings.search, placeholder: strings.search, value: search, onChange: setSearch } : undefined}
              testID={`${testID}-header`} />
          ) : null,
          )}
        </Body>
      </WindowFrame>
    </CommandWindow>
  );
};
