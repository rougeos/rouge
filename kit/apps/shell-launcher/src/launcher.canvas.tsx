// The launcher's panel on the canvas (T972), over a fake of its apps: made-up names, with the stand-in
// where an icon goes, as the canvas has no installed apps. Each is the panel as it ships: it can be
// typed in, and closing it starts it afresh. The compositor's part, showing it at the key, is not
// here.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { LauncherPanel } from "./launcherPanel.tsx";
import { useIconsAhead } from "./useIconsAhead.ts";
import { useLauncherApps, type LauncherApp } from "./useLauncherApps.ts";

//
// Constants.
//

const GROUP = "Desktop/Launcher";

const app = (name: string): LauncherApp => ({ id: `org.example.${name.replace(/\W/g, "")}`, name, icon: undefined });

const FEW: readonly LauncherApp[] = ["Files", "Settings", "Task Manager", "Tasks", "Web"].map(app);

/** Three pages, with names too long for a cell, in other scripts, and alike. */
const MANY: readonly LauncherApp[] = [
  ...FEW,
  ...[
    "Address Book", "Audio Mixer", "Backgammon", "Barcode Scanner", "Calculator", "Calendar", "Camera", "Chess", "Clock", "Code Editor",
    "Dictionary", "Disk Usage", "Document Viewer", "Drawing Board", "Éditeur de texte", "Font Viewer", "Image Viewer", "Mail", "Maps", "Music",
    "Network Tools", "Notes", "Office Spreadsheets", "Office Text Documents", "Office Presentations", "Photo Library", "Podcasts", "Radio",
    "Recorder", "Remote Desktop Connection Manager", "Screenshot", "Solitaire", "Task Planner", "Terminal", "Translator", "Video Player",
    "Virtual Machines", "Voice Notes", "Weather", "Παιχνίδια", "日本語入力",
  ].map(app),
];

const fakesOf = (apps: readonly LauncherApp[] | undefined, failed?: LauncherApp): readonly Fake[] => [
  fake(useLauncherApps, () => ({ apps, failed, start: () => {} })),
  fake(useIconsAhead, () => {}),
];

const MANY_APPS = fakesOf(MANY);
const FEW_APPS = fakesOf(FEW);
/** The first moment of a session. */
const NOT_KNOWN = fakesOf(undefined);
const ONE_FAILED = fakesOf(MANY, app("Remote Desktop Connection Manager"));

//
// Props.
//

interface PanelProps {
  readonly fakes: readonly Fake[];
}

//
// Component.
//

const Panel: FC<PanelProps> = props => {
  const { fakes } = props;
  const [closings, setClosings] = useState(0);

  return (
    <Fakes fakes={fakes}>
      <LauncherPanel closings={closings} testID="launcher" onClose={() => setClosings(closings + 1)} />
    </Fakes>
  );
};

//
// Entries.
//

export const ManyApps = entry("Launcher: many apps", () => <Panel fakes={MANY_APPS} />, { group: GROUP, size: "content" });
export const FewApps = entry("Launcher: few apps", () => <Panel fakes={FEW_APPS} />, { group: GROUP, size: "content" });
export const NotKnown = entry("Launcher: before the apps are known", () => <Panel fakes={NOT_KNOWN} />, { group: GROUP, size: "content" });
export const OneFailed = entry("Launcher: an app that did not open", () => <Panel fakes={ONE_FAILED} />, { group: GROUP, size: "content" });
