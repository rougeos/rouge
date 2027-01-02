// The split view (T822) as our apps use it (the owner, 2026-12-26: "our multi-panel apps, will look
// more like the files app with multiple panels"), one entry for each way that panes share the room
// (the owner, 2026-12-28): Files, whose preview keeps its width; Messages, whose two panels keep
// their ratio; Mail, whose last panel grows; and Files in a narrow window. The slider over each is the
// window's width, and the line beside it is what an app would keep.
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import {
  archive, chevronLeft, chevronRight, fileText, folder, house, image, inbox, music, panelLeft, panelRight, send, trash, video, type Icon as IconData,
} from "@rouge-kit/icons";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import { IconButton } from "./iconButton.tsx";
import { JoinedButtons } from "./joinedButtons.tsx";
import { List, type ListItem } from "./list.tsx";
import { Row } from "./row.tsx";
import { SearchField } from "./searchField.tsx";
import { Sidebar, type SidebarSection } from "./sidebar.tsx";
import { Slider } from "./slider.tsx";
import { SplitView, type SplitViewPane } from "./splitView.tsx";
import { Table, type TableColumn } from "./table.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./toolbar.tsx";
import { WindowFrame } from "./windowFrame.tsx";

//
// Constants.
//

interface Item {
  readonly name: string;
  readonly kind: string;
  readonly size: string;
  readonly icon: IconData;
}

const FAVORITES: SidebarSection[] = [{ id: "favorites", title: "Favorites", items: [
  { id: "home", label: "Home", icon: house },
  { id: "documents", label: "Documents", icon: folder },
  { id: "pictures", label: "Pictures", icon: image },
  { id: "music", label: "Music", icon: music },
  { id: "videos", label: "Videos", icon: video },
] }];

/** Enough of them that the sidebar scrolls: its scroll bar and its divider share a room. */
const PLACES: SidebarSection[] = [
  ...FAVORITES,
  { id: "projects", title: "Projects", items: Array.from({ length: 24 }, (_, i) => ({ id: `project-${i + 1}`, label: `Project ${i + 1}`, icon: folder })) },
];

const ITEMS: Item[] = [
  { name: "Garden", kind: "Folder", size: "", icon: folder },
  { name: "Receipts", kind: "Folder", size: "", icon: folder },
  { name: "Book list.txt", kind: "Text", size: "4 KB", icon: fileText },
  { name: "Garden plan.pdf", kind: "PDF", size: "1.2 MB", icon: fileText },
  { name: "Lake at dusk.jpg", kind: "Picture", size: "3.8 MB", icon: image },
  { name: "Reading list.txt", kind: "Text", size: "2 KB", icon: fileText },
  { name: "Recordings.zip", kind: "Archive", size: "48 MB", icon: archive },
  { name: "Trip itinerary.pdf", kind: "PDF", size: "640 KB", icon: fileText },
  { name: "Weekend notes.md", kind: "Text", size: "6 KB", icon: fileText },
];

const COLUMNS: TableColumn<Item>[] = [
  { id: "name", title: "Name", value: (i) => i.name, icon: (i) => i.icon, isIconFilled: true, iconTone: (i) => (i.kind === "Folder" ? "accent" : "secondary") },
  { id: "kind", title: "Kind", value: (i) => i.kind, width: 90 },
];

const CONVERSATIONS: ListItem[] = [
  { id: "maya", title: "Maya Okafor", subtitle: "Looks good to me. Two small notes.", avatar: "MO", accessory: "4:39 PM" },
  { id: "theo", title: "Theo Lindqvist", subtitle: "I'll be on the next train.", avatar: "TL", accessory: "4:28 PM" },
  { id: "priya", title: "Priya Raman", subtitle: "Good luck today!", avatar: "PR", accessory: "Yesterday" },
  { id: "lucia", title: "Lucia Ferreira", subtitle: "The one across from the bakery.", avatar: "LF", accessory: "Monday" },
];

const TALK = [
  { text: "Did you get a chance to read the plan for the garden?", isMine: true },
  { text: "Looks good to me. Two small notes on the second page.", isMine: false },
  { text: "The second table counts March twice, and the photo beside it is last year's.", isMine: false },
  { text: "Good catch. I'll fix both before four.", isMine: true },
];

const REPLIES = [
  { text: "The second table counts March twice, and the photo beside it is last year's.", isMine: false },
  { text: "Which photo do you mean, the one with the shed?", isMine: true },
  { text: "Yes, that one. The new one is in Pictures.", isMine: false },
];

const MAILBOXES: SidebarSection[] = [{ id: "mailboxes", title: "Mailboxes", items: [
  { id: "inbox", label: "Inbox", icon: inbox },
  { id: "sent", label: "Sent", icon: send },
  { id: "archive", label: "Archive", icon: archive },
  { id: "trash", label: "Trash", icon: trash },
] }];

const LETTER = [
  "Hello,",
  "Looks good to me. Two small notes on the second page: the second table counts March twice, and the photo beside it is last year's.",
  "If you send me the new one before four, I'll put it in and pass the whole thing on tonight.",
  "Maya",
];

//
// Props.
//

interface SampleProps {
  readonly title: string;
  readonly subtitle?: string;
  /** The window's width at the start, and the most the entry has room for. */
  readonly width: number;
  readonly maxWidth: number;
  /** With the sizes an app starts with. The first and the last, where they can be hidden, have a button in the toolbar. */
  readonly panes: readonly SplitViewPane[];
}

interface FilesSampleProps {
  readonly width: number;
  /** With the panes that can be hidden hidden. */
  readonly isAlone?: boolean;
}

interface TalkProps {
  readonly messages: readonly { readonly text: string; readonly isMine: boolean }[];
}

//
// Style.
//

const Stack = tiwi.view`
  flex
  flex-col
  gap-3
`;

// Over the window: under it they would stand in its shadow.
const Controls = tiwi(Row)`
  items-center
  gap-controls
`;

const WidthBox = tiwi.view`
  w-[180px]
`;

const Readout = tiwi.text`
  text-xs
  text-secondary
`;

const SearchBox = tiwi.view`
  w-[180px]
  shrink
`;

const Preview = tiwi(Column)`
  grow
  items-center
  justify-center
  gap-2
  p-4
`;

const PreviewName = tiwi.text`
  text-sm
  font-semibold
  truncate
`;

const PreviewDetail = tiwi.text`
  text-xs
  text-secondary
`;

const Page = tiwi(Column)`
  gap-3
  p-4
`;

const Heading = tiwi.text`
  text-sm
  font-semibold
`;

const Paragraph = tiwi.text`
  text-sm
  whitespace-normal
`;

const Messages = tiwi(Column)`
  grow
  justify-end
  gap-2
  p-4
`;

const Line = tiwi(Row)`
  w-full

  ${{
    side: {
      mine: `justify-end`,
      theirs: `justify-start`,
    },
  }}
`;

const Bubble = tiwi.view`
  max-w-[320px]
  min-w-0
  shrink
  px-3
  py-1.5
  rounded-[18px]
  corner-continuous

  ${{
    side: {
      mine: `
        bg-accent/30
        dark:bg-accent/60
      `,
      theirs: `bg-fill-2`,
    },
  }}
`;

//
// Component.
//

const Talk: FC<TalkProps> = props => {
  const { messages } = props;
  return (
    <Messages>
      {messages.map((m) => (
        <Line key={m.text} $side={m.isMine ? "mine" : "theirs"}>
          <Bubble $side={m.isMine ? "mine" : "theirs"}><Paragraph>{m.text}</Paragraph></Bubble>
        </Line>
      ))}
    </Messages>
  );
};

/** A window over `panes`: it keeps their sizes and what is hidden, as an app would. */
const Sample: FC<SampleProps> = props => {
  const { title, subtitle, width, maxWidth, panes } = props;
  const [windowWidth, setWindowWidth] = useState(width);
  const [sizes, setSizes] = useState<Record<string, number>>({});
  const [hidden, setHidden] = useState<Record<string, boolean>>(() => Object.fromEntries(panes.map((p) => [p.id, !!p.isCollapsed])));
  const shown = panes.map((p): SplitViewPane => {
    if (p.width !== undefined) {
      return { ...p, width: sizes[p.id] ?? p.width, isCollapsed: hidden[p.id] };
    }
    return p.share === undefined ? p : { ...p, share: sizes[p.id] ?? p.share, isCollapsed: hidden[p.id] };
  });
  const kept = shown.flatMap((p) => {
    const size = p.width === undefined ? p.share && `${Math.round(p.share * 100)}%` : `${p.width} pt`;
    return size ? [`${p.label} ${size}${p.isCollapsed ? " (hidden)" : ""}`] : [];
  });
  const toggle = (id: string) => setHidden((all) => ({ ...all, [id]: !all[id] }));
  const first = shown[0], last = shown[shown.length - 1];
  const toolbar = (
    <Toolbar label={title}>
      {first.isCollapsible ? <IconButton icon={panelLeft} label="Sidebar" onPress={() => toggle(first.id)} testID="split-toggle" /> : undefined}
      <JoinedButtons label="Navigation">
        <IconButton icon={chevronLeft} label="Back" isDisabled />
        <IconButton icon={chevronRight} label="Forward" isDisabled />
      </JoinedButtons>
      <ToolbarTitle title={title} subtitle={subtitle} />
      <ToolbarSpace />
      <SearchBox><SearchField variant="light" /></SearchBox>
      {last.isCollapsible ? <IconButton icon={panelRight} label={last.label} onPress={() => toggle(last.id)} testID="split-toggle-last" /> : undefined}
    </Toolbar>
  );
  return (
    <Stack>
      <Controls role="none">
        <WidthBox role="none"><Slider label="Window width" min={680} max={maxWidth} step={1} size="small" value={windowWidth} onChange={setWindowWidth} testID="split-window" /></WidthBox>
        <Readout testID="split-readout">{`Window ${windowWidth} pt. The app keeps: ${kept.join(", ")}`}</Readout>
      </Controls>
      <WindowFrame title={title} layout="unified" width={windowWidth} height={560} toolbar={toolbar}>
        <SplitView
          panes={shown}
          testID="split"
          onResize={(pane, size, also) => setSizes((all) => ({ ...all, [pane]: size, ...also }))}
          onCollapsedChange={(pane, isCollapsed) => setHidden((all) => ({ ...all, [pane]: isCollapsed }))}
        />
      </WindowFrame>
    </Stack>
  );
};

const FilesSample: FC<FilesSampleProps> = props => {
  const { width, isAlone } = props;
  const [selected, setSelected] = useState("Garden plan.pdf");
  const item = ITEMS.find((i) => i.name === selected);
  return (
    <Sample title="Documents" subtitle={`${ITEMS.length} items`} width={width} maxWidth={980} panes={[
      { id: "favorites", label: "Sidebar", width: 200, minWidth: 160, isSidebar: true, isCollapsible: true, isCollapsed: isAlone, content: <Sidebar label="Places" sections={PLACES} defaultSelected="documents" /> },
      { id: "files", label: "Files", minWidth: 260, content: (
        <Table label="Documents" rows={ITEMS} rowKey={(i) => i.name} columns={COLUMNS} rowHeight={26} selected={[selected]} shouldBounce shouldAutoFocus
          onSelectionChange={(keys) => setSelected(keys[0] ?? "")} />
      ) },
      { id: "preview", label: "Preview", width: 360, minWidth: 200, isCollapsible: true, isCollapsed: isAlone, content: (
        <Preview>
          {item ? <Icon icon={item.icon} size={64} /> : undefined}
          <PreviewName>{item?.name ?? "No selection"}</PreviewName>
          <PreviewDetail>{item ? [item.kind, item.size].filter(Boolean).join(", ") : ""}</PreviewDetail>
        </Preview>
      ) },
    ]} />
  );
};

const MessagesSample: FC = () => (
  <Sample title="Maya Okafor" width={1060} maxWidth={1060} panes={[
    { id: "conversations", label: "Sidebar", width: 260, minWidth: 200, isSidebar: true, isCollapsible: true, content: <List label="Conversations" items={CONVERSATIONS} defaultSelected={["maya"]} isInSidebar /> },
    { id: "conversation", label: "Conversation", minWidth: 300, content: <Talk messages={TALK} /> },
    { id: "thread", label: "Thread", share: 0.45, minWidth: 260, content: <><Page><Heading>Thread</Heading></Page><Talk messages={REPLIES} /></> },
  ]} />
);

const MailSample: FC = () => (
  <Sample title="Inbox" subtitle="4 messages" width={1060} maxWidth={1060} panes={[
    { id: "mailboxes", label: "Sidebar", width: 200, minWidth: 160, isSidebar: true, isCollapsible: true, content: <Sidebar label="Mailboxes" sections={MAILBOXES} defaultSelected="inbox" /> },
    { id: "list", label: "List", width: 320, minWidth: 220, content: <List label="Messages" items={CONVERSATIONS} defaultSelected={["maya"]} /> },
    { id: "message", label: "Message", minWidth: 300, content: (
      <Page>
        <Heading>The plan for the garden</Heading>
        {LETTER.map((line) => <Paragraph key={line}>{line}</Paragraph>)}
      </Page>
    ) },
  ]} />
);

const ThreeSample: FC<FilesSampleProps> = props => {
  const { width } = props;
  return (
    <Sample title="Three panels" width={width} maxWidth={1060} panes={[
      { id: "one", label: "One", share: 0.5, minWidth: 160, content: <List label="Messages" items={CONVERSATIONS} defaultSelected={["maya"]} /> },
      { id: "two", label: "Two", share: 0.3, minWidth: 160, content: <Talk messages={REPLIES} /> },
      { id: "three", label: "Three", minWidth: 160, content: <Page><Heading>Thread</Heading></Page> },
    ]} />
  );
};

//
// Entries.
//

const group = "Components/Split View";
const keywords = ["divider", "resizable panels", "splitter"];

export const FilesPanels = entry("Panels: Files with a preview", () => <FilesSample width={980} />, { group, keywords, padding: 24, size: [1040, 660], background: "sunken" });
export const MessagesPanels = entry("Panels: Messages with a thread", () => <MessagesSample />, { group, keywords, padding: 24, size: [1120, 660], background: "sunken" });
export const MailPanels = entry("Panels: Mail", () => <MailSample />, { group, keywords, padding: 24, size: [1120, 660], background: "sunken" });
export const ThreePanels = entry("Panels: three that keep their shares", () => <ThreeSample width={1060} />, { group, keywords, padding: 24, size: [1120, 660], background: "sunken" });
export const ThreePanelsNarrow = entry("Panels: three shares in a narrow window", () => <ThreeSample width={680} />, { group, keywords, padding: 24, size: [1040, 660], background: "sunken" });
export const NarrowPanels = entry("Panels: a narrow window", () => <FilesSample width={680} />, { group, keywords, padding: 24, size: [1040, 660], background: "sunken" });
export const AlonePanel = entry("Panels: one shown, the others hidden", () => <FilesSample width={980} isAlone />, { group, keywords, padding: 24, size: [1040, 660], background: "sunken" });
