// The split view: a sidebar beside the content, a list between the two, and a window too narrow for
// the widths the person prefers.
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { fileText, folder, image, music, panelLeft, video } from "@rouge-kit/icons";
import { IconButton } from "./iconButton.tsx";
import { List, type ListItem } from "./list.tsx";
import { Sidebar, type SidebarSection } from "./sidebar.tsx";
import { SplitView, type SplitViewPane } from "./splitView.tsx";
import { Toolbar, ToolbarTitle } from "./toolbar.tsx";
import type { WindowLayout } from "./window-context.ts";
import { WindowContent } from "./windowContent.tsx";
import { WindowFrame } from "./windowFrame.tsx";

//
// Constants.
//

const PLACES: SidebarSection[] = [
  { id: "places", title: "Places", items: [
    { id: "documents", label: "Documents", icon: folder },
    { id: "pictures", label: "Pictures", icon: image },
    { id: "music", label: "Music", icon: music },
    { id: "videos", label: "Videos", icon: video },
  ] },
  { id: "projects", title: "Projects", items: Array.from({ length: 24 }, (_, i) => ({ id: `project-${i + 1}`, label: `Project ${i + 1}`, icon: folder })) },
];

const FILES: ListItem[] = ["Annual Report", "Budget", "Contract", "Floor Plan", "Invoice", "Letter", "Minutes", "Proposal", "Schedule", "Summary"]
  .map((title, i) => ({ id: `file-${i + 1}`, title, icon: fileText, accessory: `${12 + i * 7} KB` }));

const MESSAGES: ListItem[] = [
  { id: "maya", title: "Maya Okafor", subtitle: "Looks good to me. Two small notes on the second page.", avatar: "MO", accessory: "4:39 PM" },
  { id: "theo", title: "Theo Lindqvist", subtitle: "The train is delayed again, so I'll be on the next one.", avatar: "TL", accessory: "4:28 PM" },
  { id: "priya", title: "Priya Raman", subtitle: "Good luck today!", avatar: "PR", accessory: "Yesterday" },
  { id: "lucia", title: "Lucia Ferreira", subtitle: "It's the one on the corner, across from the bakery.", avatar: "LF", accessory: "Monday" },
];

const MESSAGE = "Looks good to me. Two small notes on the second page: the second table counts March twice, and the photo beside it is last year's. If you send me the new one before four, I'll put it in and pass the whole thing on tonight.";

//
// Props.
//

interface SampleProps {
  readonly title: string;
  readonly width: number;
  readonly layout?: WindowLayout;
  readonly hasMessages?: boolean;
}

interface SampleWindowProps {
  readonly title: string;
  readonly width: number;
  readonly layout: WindowLayout;
  readonly readout: string;
  readonly children: ReactNode;
  readonly onToggle: () => void;
}

//
// Style.
//

const Stack = tiwi.view`
  flex
  flex-col
  gap-3
`;

const Readout = tiwi.text`
  text-xs
  text-secondary
`;

const Message = tiwi.text`
  p-4
  text-sm
  whitespace-normal
`;

//
// Component.
//

const SampleWindow: FC<SampleWindowProps> = props => {
  const { title, width, layout, readout, children, onToggle } = props;
  const toolbar = (
    <Toolbar label={title}>
      <IconButton icon={panelLeft} label="Sidebar" onPress={onToggle} testID="split-toggle" />
      <ToolbarTitle title={title} />
    </Toolbar>
  );
  return (
    <Stack>
      <WindowFrame title={title} layout={layout} width={width} height={440} toolbar={toolbar}>{children}</WindowFrame>
      <Readout testID="split-readout">{readout}</Readout>
    </Stack>
  );
};

const Sample: FC<SampleProps> = props => {
  const { title, width, layout = "unified", hasMessages = false } = props;
  const [widths, setWidths] = useState<Record<string, number>>({ places: 200, messages: 260 });
  const [isHidden, setHidden] = useState(false);
  const onResize = (pane: string, w: number) => setWidths((all) => ({ ...all, [pane]: w }));

  const messages: SplitViewPane[] = [
    { id: "messages", label: "Messages", width: widths.messages, minWidth: 200, maxWidth: 400, content: <List label="Messages" items={MESSAGES} defaultSelected={["maya"]} /> },
    { id: "message", label: "Message", minWidth: 240, content: <Message>{MESSAGE}</Message> },
  ];
  const panes: SplitViewPane[] = [
    { id: "places", label: "Places", width: widths.places, minWidth: 160, isCollapsible: true, isCollapsed: isHidden, content: <Sidebar label="Places" sections={PLACES} defaultSelected="documents" /> },
    { id: "content", label: "Content", minWidth: hasMessages ? 440 : 320, content: (
      <WindowContent>
        {hasMessages ? <SplitView testID="split-inner" panes={messages} onResize={onResize} /> : <List label="Files" items={FILES} />}
      </WindowContent>
    ) },
  ];
  return (
    <SampleWindow title={title} width={width} layout={layout} onToggle={() => setHidden((v) => !v)}
      readout={`The app keeps: Places ${widths.places} pt${isHidden ? ", hidden" : ""}${hasMessages ? `, Messages ${widths.messages} pt` : ""}`}>
      <SplitView testID="split" panes={panes} onResize={onResize} onCollapsedChange={(_, isCollapsed) => setHidden(isCollapsed)} />
    </SampleWindow>
  );
};

//
// Entries.
//

const group = "Components/Split View";
const keywords = ["divider", "resizable panes", "splitter"];

export const TwoPanes = entry("Split view: two panes", () => <Sample title="Documents" width={760} />, { group, keywords, padding: 24, size: [820, 540] });
export const ThreePanes = entry("Split view: three panes", () => <Sample title="Inbox" width={960} hasMessages />, { group, keywords, padding: 24, size: [1020, 540] });
export const Narrow = entry("Split view: a narrow window", () => <Sample title="Documents" width={500} />, { group, keywords, padding: 24, size: [560, 540] });
export const Divided = entry("Split view: a line between the panes", () => <Sample title="Inbox" width={960} layout="divided" hasMessages />, { group, keywords, padding: 24, size: [1020, 540] });
