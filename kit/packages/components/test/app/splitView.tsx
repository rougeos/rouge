// A split view as an app has it (test/split_view.py, T822): the app keeps the sizes and what is
// hidden, and says both, and what it was told, for the check to read.
//
// SPLIT_PANES picks the panes, one set for each way they share the room: `files` (the preview keeps
// its width), `messages` (the thread keeps its share), `mail` (the last one grows), `three` (no
// sidebar: two panes keep their shares and the last takes the rest, T3162), `two` (no sidebar: one
// share and the rest, T3163). `own` is `files`
// with a sidebar that is not the library's: one element of the app's, as large as it is let, that
// takes the focus and so every press on it. `lists` is `files` with two lists side by side, and
// SPLIT_TARGET says which element is named to get the focus of a pane that hides. SPLIT_KEPT gives back what an earlier run kept.
// SPLIT_FIXED makes the preview of `files` one that cannot be hidden, SPLIT_DIVIDED the window's layout
// the divided one. SPLIT_BUSY keeps the app's thread busy for 40 of every 50 ms.
import { useRef, useState, type FC } from "react";
import { render, type HostNode } from "@rouge-kit/react";
import { fileText, panelLeft, panelRight } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import {
  Button, IconButton, List, Row, Sidebar, SplitView, Toolbar, WindowFrame, type ListItem, type SidebarSection, type SplitViewPane,
} from "../../src/index.ts";

//
// Types.
//

interface Kept {
  readonly sizes: Readonly<Record<string, number>>;
  readonly hidden: Readonly<Record<string, boolean>>;
}

//
// Constants.
//

const SET = process.env.SPLIT_PANES ?? "files";
// `second`: the box of the second list. `empty`: a ref that nothing has. `elsewhere`: a box in the
// preview. `bare`: a box in the same pane with nothing in it that takes the focus.
const TARGET = process.env.SPLIT_TARGET;
const START: Kept = JSON.parse(process.env.SPLIT_KEPT ?? '{"sizes":{},"hidden":{}}');

// Enough of them that the sidebar scrolls: its scroll bar and its divider share a room.
const PLACES: SidebarSection[] = [{ id: "all", title: "Places", items: Array.from({ length: 60 }, (_, i) => ({ id: `p${i}`, label: `Place ${i}`, icon: fileText })) }];
const ITEMS: ListItem[] = Array.from({ length: 40 }, (_, i) => ({ id: `i${i}`, title: `Item ${i}`, icon: fileText }));

if (process.env.SPLIT_BUSY) {
  setInterval(() => {
    const end = Date.now() + 40;
    while (Date.now() < end) { /* busy */ }
  }, 50);
}

//
// Style.
//

const Own = tiwi.view`
  grow
  bg-fill-2
  focus-visible:ring-2
  ring-focus-ring
`;

const Lists = tiwi(Row)`
  h-full
`;

const Box = tiwi.view`
  flex
  flex-col
  w-[150px]
  h-full
`;

// Read by the check only.
const Said = tiwi.view`
  w-0
  h-0
`;

//
// Component.
//

const App: FC = () => {
  const [kept, setKept] = useState(START);
  const [told, setTold] = useState<readonly string[]>([]);
  const { sizes, hidden } = kept;
  const toggle = (pane: string) => setKept((k) => ({ ...k, hidden: { ...k.hidden, [pane]: !k.hidden[pane] } }));

  const second = useRef<HostNode>(null), empty = useRef<HostNode>(null), elsewhere = useRef<HostNode>(null), bare = useRef<HostNode>(null);
  const target = { second, empty, elsewhere, bare }[TARGET ?? ""];

  const items = <List label="Items" items={ITEMS} defaultSelected={["i0"]} testID="items" />;
  const inside = <Button testID="inside">Inside</Button>;
  const list = (name: string) => (
    <List label={name} items={ITEMS} defaultSelected={["i0"]} onSelectionChange={(keys) => setTold((all) => [...all, `${name}:${keys.join()}`])} testID={name} />
  );
  const places: SplitViewPane = {
    id: "places", label: "Places", width: sizes.places ?? 200, minWidth: 160, isSidebar: true, isCollapsible: true, isCollapsed: hidden.places,
    content: SET === "own" ? <Own focusable role="group" aria-label="Own" testID="own" /> : <Sidebar label="Places" sections={PLACES} defaultSelected="p0" testID="side" />,
  };
  const panes: readonly SplitViewPane[] = SET === "two" ? [
    { id: "places", label: "One", share: sizes.places ?? 0.5, minWidth: 160, content: items },
    { id: "main", label: "Two", minWidth: 200, content: <Box>{inside}</Box> },
  ] : SET === "three" ? [
    { id: "places", label: "One", share: sizes.places ?? 0.5, minWidth: 160, content: items },
    { id: "main", label: "Two", share: sizes.main ?? 0.3, minWidth: 200, content: <Box>{inside}</Box> },
    { id: "last", label: "Three", minWidth: 200, content: <Box /> },
  ] : SET === "messages" ? [
    places,
    { id: "main", label: "Conversation", minWidth: 300, content: items },
    { id: "last", label: "Thread", share: sizes.last ?? 0.4, minWidth: 260, isCollapsible: true, isCollapsed: hidden.last, content: inside },
  ] : SET === "mail" ? [
    places,
    { id: "main", label: "List", width: sizes.main ?? 320, minWidth: 220, maxWidth: 480, isCollapsible: true, isCollapsed: hidden.main, content: items },
    { id: "last", label: "Message", minWidth: 300, content: inside },
  ] : SET === "lists" ? [
    places,
    { id: "main", label: "Files", minWidth: 300, focusTarget: target, content: <Lists><Said ref={bare} /><Box>{list("first")}</Box><Box ref={second}>{list("second")}</Box></Lists> },
    { id: "last", label: "Preview", width: 200, minWidth: 200, isCollapsible: true, isCollapsed: hidden.last, content: <Box ref={elsewhere}>{inside}</Box> },
  ] : [
    places,
    { id: "main", label: "Files", minWidth: 260, content: items },
    { id: "last", label: "Preview", width: sizes.last ?? 300, minWidth: 200, isCollapsible: !process.env.SPLIT_FIXED, isCollapsed: hidden.last, content: inside },
  ];

  const toolbar = (
    <Toolbar label="Trial">
      <IconButton icon={panelLeft} label="Sidebar" onPress={() => toggle("places")} testID="toggle-places" />
      <IconButton icon={panelRight} label="Last" onPress={() => toggle("last")} testID="toggle-last" />
      <Said role="status" aria-label={`out-kept=${JSON.stringify(kept)}`} testID="out-kept" />
      <Said role="status" aria-label={`out-told=${told.join(" ")}`} testID="out-told" />
    </Toolbar>
  );
  return (
    <WindowFrame title="Trial" isAppWindow layout={process.env.SPLIT_DIVIDED ? "divided" : "unified"} toolbar={toolbar}>
      <SplitView
        panes={panes}
        testID="s"
        onResize={(pane, size, also) => {
          setKept((k) => ({ ...k, sizes: { ...k.sizes, [pane]: size, ...also } }));
          // One entry for one call, whatever it says.
          setTold((all) => [...all, [[pane, size], ...Object.entries(also ?? {})].map((s) => s.join("=")).join("+")]);
        }}
        onCollapsedChange={(pane, isCollapsed) => {
          setKept((k) => ({ ...k, hidden: { ...k.hidden, [pane]: isCollapsed } }));
          setTold((all) => [...all, `${pane}:${isCollapsed ? "hidden" : "shown"}`]);
        }}
      />
    </WindowFrame>
  );
};

render(<App />);
