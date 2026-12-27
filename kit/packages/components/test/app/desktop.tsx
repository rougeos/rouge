// The desktop pieces under test (test/behaviour.py, desktop_checks): each with a readout of what
// it did, driven with real pointer and keyboard input and read through the inspect interface.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { chevronLeft, chevronRight, eject, ellipsis, fileText, folder, hardDrive, house, inbox, panelLeft, share, star, trash } from "@rouge-kit/icons";
import { Button, IconButton, JoinedButtons, SearchField, Sidebar, Slider, Toolbar, ToolbarGroup, ToolbarSpace, ToolbarTitle, WindowFrame, type SidebarAction, type SidebarItem, type SidebarSection } from "../../src/index.ts";

//
// Constants.
//

const SECTIONS: SidebarSection[] = [
  { id: "fav", title: "Favorites", items: [
    { id: "home", label: "Home", icon: house },
    { id: "docs", label: "Documents", icon: fileText, children: [
      { id: "reports", label: "Reports", icon: folder, children: [{ id: "q3", label: "Third Quarter", icon: folder }] },
      { id: "letters", label: "Letters", icon: folder },
    ] },
  ] },
  { id: "mail", title: "Mailboxes", items: [
    { id: "inbox", label: "Inbox", icon: inbox, badge: 12 },
    { id: "archive", label: "Archive", icon: folder, isDisabled: true },
    { id: "starred", label: "Starred", icon: star },
    { id: "trash", label: "Trash", icon: trash },
  ] },
];
const LONG: SidebarSection[] = [{ id: "all", title: "All", items: Array.from({ length: 2000 }, (_, i) => ({ id: `n${i}`, label: `Note ${i + 1}`, icon: fileText })) }];
// Disks that share one action, named for each row (T2038), two of them under one label and told
// apart by what their badges say (T2046).
const disk = (id: string, n: number): SidebarItem => ({
  id, label: "Atlas 7", icon: hardDrive, badge: n, badgeLabel: `Disk ${n}`,
  children: [{ id: `${id}-media`, label: "Media", icon: folder, actions: [] }],
});
const DISKS: SidebarItem[] = [disk("ssd", 1), disk("usb", 2), { id: "card", label: "Camera Card", icon: hardDrive }];
const EJECT: SidebarAction[] = [{ id: "eject", icon: eject, label: (item) => (item.badgeLabel ? t`Eject ${item.label}, ${item.badgeLabel}` : t`Eject ${item.label}`) }];

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly v: unknown;
}

//
// Style.
//

const Readout = tiwi.text`
  text-xs
`;

const Page = tiwi.view`
  flex
  flex-col
  gap-4
  p-6
  bg-surface-1
  w-full
  h-full
`;

const SearchBox = tiwi.view`
  w-[180px]
`;

const Panes = tiwi.view`
  flex
  flex-row
  gap-6
`;

const PlacesPane = tiwi.view`
  flex
  flex-col
  w-[220px]
  h-[360px]
  bg-surface-2
  rounded-lg
`;

const NotesPane = tiwi.view`
  flex
  flex-col
  w-[220px]
  h-[300px]
  bg-surface-2
  rounded-lg
`;

const Readouts = tiwi.view`
  flex
  flex-col
`;

const DisksPane = tiwi.view`
  flex
  flex-col
  w-[220px]
  h-[150px]
  bg-surface-2
  rounded-lg
`;

const Gap = tiwi.view`
  h-2
`;

const LastRow = tiwi.view`
  flex
  flex-row
  items-center
  gap-3
`;

const SliderBox = tiwi.view`
  w-[218px]
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, v } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${String(v)}`}>{`${id}=${String(v)}`}</Readout>;
};

const App: FC = () => {
  const [sel, setSel] = useState("home");
  const [open, setOpen] = useState<string[]>([]);
  const [act, setAct] = useState("");
  const [long, setLong] = useState("n0");
  const [toggles, setToggles] = useState(0);
  const [q, setQ] = useState("");
  const [found, setFound] = useState("");
  const [joined, setJoined] = useState("");
  const [disks, setDisks] = useState(DISKS);
  const [ejected, setEjected] = useState("");
  // T157: a toggle and a popup's trigger, side by side, to turn a member on.
  const [dOn, setDOn] = useState(false);
  const [dOpen, setDOpen] = useState(false);
  // A slider that follows the pointer (T135, docs/drags.md), its app answering each change 40 ms
  // late, as a busy app would.
  const [fs, setFs] = useState(50);
  const [fsEnd, setFsEnd] = useState(0);
  return (
    <Page>
    <WindowFrame testID="win" title="Files" width={760} height={60} toolbar={
      <Toolbar label="Files" testID="tb">
        <ToolbarGroup label="Navigation"><IconButton testID="tb-sidebar" icon={panelLeft} label="Sidebar" onPress={() => setToggles((n) => n + 1)} /></ToolbarGroup>
        {/* Joined buttons (T126): three members, the last disabled. */}
        <JoinedButtons label="History" testID="jb">
          <IconButton testID="jb-0" icon={chevronLeft} label="Back" onPress={() => setJoined((j) => j + "b")} />
          <IconButton testID="jb-1" icon={chevronRight} label="Forward" onPress={() => setJoined((j) => j + "f")} />
          <IconButton testID="jb-2" icon={share} label="Share" isDisabled />
        </JoinedButtons>
        <ToolbarTitle title="Files" subtitle="3 Items" testID="tb-title" />
        <ToolbarSpace />
        <SearchBox><SearchField testID="find" variant="light" value={q} onChange={setQ} onSubmit={setFound} /></SearchBox>
      </Toolbar>
    } />
    <Panes>
      <PlacesPane>
        <Sidebar testID="sb" label="Places" sections={SECTIONS} selected={sel} onSelect={setSel} expanded={open} onExpandedChange={setOpen}
          actions={[{ id: "more", label: "More", icon: ellipsis }]} onAction={(r, x) => setAct(`${r}:${x}`)} />
      </PlacesPane>
      <NotesPane>
        <Sidebar testID="long" label="Notes" sections={LONG} selected={long} onSelect={setLong} />
      </NotesPane>
      <Readouts>
        <Out id="out-sb" v={sel} />
        <Out id="out-open" v={open.join(",")} />
        <Out id="out-act" v={act} />
        <Out id="out-long" v={long} />
        <Out id="out-toggles" v={toggles} />
        <Out id="out-q" v={q} />
        <Out id="out-found" v={found} />
        <Out id="out-joined" v={joined} />
        <Out id="out-eject" v={ejected} />
        <JoinedButtons label="Zoom" size="small" testID="jc">
          <Button testID="jc-0" onPress={() => setJoined((j) => j + "0")}>Smaller</Button>
          <Button testID="jc-1" onPress={() => setJoined((j) => j + "1")}>Actual Size</Button>
          <Button testID="jc-2" onPress={() => setJoined((j) => j + "2")}>Larger</Button>
        </JoinedButtons>
        {/* T157: separators beside a member that is on (a toggle, a popup open). */}
        <Gap />
        <JoinedButtons label="View" size="small" testID="jd">
          <IconButton testID="jd-0" icon={star} label="Favorite" isChecked={dOn} onPress={() => setDOn((v) => !v)} />
          <IconButton testID="jd-1" icon={ellipsis} label="More" popup="menu" isOpen={dOpen} onPress={() => setDOpen((v) => !v)} />
          <IconButton testID="jd-2" icon={share} label="Share" />
        </JoinedButtons>
        <DisksPane>
          <Sidebar testID="disks" label="Disks" sections={[{ id: "disks", items: disks }]} actions={EJECT} actionsShown="always" defaultExpanded={["ssd", "usb"]}
            onAction={(r, x) => setEjected(`${r}:${x}`)} />
        </DisksPane>
        <JoinedButtons label="Disks" size="small" testID="je">
          <Button testID="disks-reverse" onPress={() => setDisks((d) => [...d].reverse())}>Reverse</Button>
          <Button testID="disks-remove" onPress={() => setDisks((d) => d.slice(1))}>Remove First</Button>
        </JoinedButtons>
      </Readouts>
    </Panes>
    {/* A row of its own, below everything else, so that it moves nothing above it. */}
    <LastRow>
      <SliderBox><Slider testID="fs" label="Follows" min={0} max={100} value={fs}
        onChange={(v) => { const end = Date.now() + 40; while (Date.now() < end) { /* busy */ } setFs(v); }} onChangeEnd={() => setFsEnd((n) => n + 1)} /></SliderBox>
      <Out id="out-fs" v={fs} />
      <Out id="out-fs-end" v={fsEnd} />
      {/* A title with no subtitle, for the toolbar_title checks (T166); at the end of the last row, so that it moves nothing above it. */}
      <WindowFrame testID="win2" title="Notes" width={340} height={44} toolbar={
        <Toolbar label="Notes" testID="tb2">
          <ToolbarGroup label="Navigation"><IconButton testID="tb2-sidebar" icon={panelLeft} label="Sidebar" onPress={() => setToggles((n) => n + 1)} /></ToolbarGroup>
          <ToolbarTitle title="Notes" testID="tb2-title" />
        </Toolbar>
      } />
    </LastRow>
    </Page>
  );
};

render(<App />);
