// The desktop pieces under test (test/behaviour.py, desktop_checks): each with a readout of what
// it did, driven with real pointer and keyboard input and read through the inspect interface.
import { useState } from "react";
import { render } from "@rouge-kit/react";
import { ellipsis, fileText, folder, house, inbox, star, trash } from "@rouge-kit/icons";
import { Sidebar, type SidebarSection } from "../../src/index.ts";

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
    { id: "archive", label: "Archive", icon: folder, disabled: true },
    { id: "starred", label: "Starred", icon: star },
    { id: "trash", label: "Trash", icon: trash },
  ] },
];
const LONG: SidebarSection[] = [{ id: "all", title: "All", items: Array.from({ length: 2000 }, (_, i) => ({ id: `n${i}`, label: `Note ${i + 1}`, icon: fileText })) }];

function Out({ id, v }: { id: string; v: unknown }) {
  return <text testID={id} role="status" aria-label={`${id}=${String(v)}`} className="text-xs">{`${id}=${String(v)}`}</text>;
}

function App() {
  const [sel, setSel] = useState("home");
  const [open, setOpen] = useState<string[]>([]);
  const [act, setAct] = useState("");
  const [long, setLong] = useState("n0");
  return (
    <view className="flex flex-row gap-6 p-6 bg-surface-1 w-full h-full">
      <view className="flex flex-col w-[220px] h-[360px] bg-surface-2 rounded-lg">
        <Sidebar testID="sb" label="Places" sections={SECTIONS} selected={sel} onSelect={setSel} expanded={open} onExpandedChange={setOpen}
          actions={[{ id: "more", label: "More", icon: ellipsis }]} onAction={(r, x) => setAct(`${r}:${x}`)} />
      </view>
      <view className="flex flex-col w-[220px] h-[300px] bg-surface-2 rounded-lg">
        <Sidebar testID="long" label="Notes" sections={LONG} selected={long} onSelect={setLong} />
      </view>
      <view className="flex flex-col">
        <Out id="out-sb" v={sel} />
        <Out id="out-open" v={open.join(",")} />
        <Out id="out-act" v={act} />
        <Out id="out-long" v={long} />
      </view>
    </view>
  );
}

render(<App />);
