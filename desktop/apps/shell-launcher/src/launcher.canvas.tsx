// The launcher's panel on the canvas (T972), over a fake of its apps: made-up names, with the stand-in
// where an icon goes, as the canvas has no installed apps. Each is the panel as it ships: it can be
// typed in, and closing it starts it afresh. The compositor's part, showing it at the key, is not
// here. The sums and conversions are also shown as they stand once typed (T143).
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { LauncherField } from "./launcherField.tsx";
import { LauncherPanel } from "./launcherPanel.tsx";
import { LauncherPlate } from "./launcherPlate.tsx";
import { LauncherResults } from "./launcherResults.tsx";
import { answerTo } from "./sums.ts";
import { useAppCommands } from "./useAppCommands.ts";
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

/** Names that begin alike, as an office suite's do, among short ones and one that needs more than two lines (T2475). */
const ALIKE: readonly LauncherApp[] = [
  "Files", "LibreOffice", "LibreOffice Base", "LibreOffice Calc", "LibreOffice Draw", "LibreOffice Impress", "LibreOffice Math", "LibreOffice Writer",
  "Mail", "Maps", "Music", "Notes", "Office Presentations", "Office Spreadsheets", "Remote Desktop Connection Manager", "Settings", "Tasks", "Terminal", "Weather", "Web",
].map(app);

const fakesOf = (apps: readonly LauncherApp[] | undefined, failed?: LauncherApp): readonly Fake[] => [
  fake(useLauncherApps, () => ({ apps, failed, start: () => {} })),
  fake(useAppCommands, () => ({ front: undefined, desktopCommands: [], run: () => {} })),
  fake(useIconsAhead, () => {}),
];

const MANY_APPS = fakesOf(MANY);
const ALIKE_APPS = fakesOf(ALIKE);
const FEW_APPS = fakesOf(FEW);
/** The first moment of a session. */
const NOT_KNOWN = fakesOf(undefined);
const ONE_FAILED = fakesOf(MANY, app("Remote Desktop Connection Manager"));
const NONE: readonly LauncherApp[] = [];
/** An app whose name is also a sum: it stays first. */
const PERCENT = [app("100% Orange Juice")];

//
// Props.
//

interface PanelProps {
  readonly fakes: readonly Fake[];
}

interface TypedProps {
  readonly text: string;
  readonly apps: readonly LauncherApp[];
  readonly isCopied: boolean;
}

//
// Component.
//

const Panel: FC<PanelProps> = props => {
  const { fakes } = props;
  const [closings, setClosings] = useState(0);

  return (
    <Fakes fakes={fakes}>
      <LauncherPanel key={closings} testID="launcher" onClose={() => setClosings(closings + 1)} />
    </Fakes>
  );
};

const Typed: FC<TypedProps> = props => {
  const { text, apps, isCopied } = props;
  const answer = answerTo(text, "en");

  return (
    <LauncherPlate
      label="Launcher"
      field={<LauncherField text={text} placeholder="Search" keys={[]} activeID={undefined} view="apps" testID="typed-field" onChangeText={() => {}} onKey={() => {}} onSwitch={undefined} />}
      testID="typed"
    >
      <LauncherResults
        apps={apps}
        answer={answer}
        isCopied={isCopied}
        commandsApp={undefined}
        commands={[]}
        selected={0}
        testID="typed"
        onOpen={() => {}}
        onRun={() => {}}
        onCopy={() => {}}
      />
    </LauncherPlate>
  );
};

//
// Entries.
//

export const ManyApps = entry("Launcher: many apps", () => <Panel fakes={MANY_APPS} />, { group: GROUP, size: "content" });
export const FewApps = entry("Launcher: few apps", () => <Panel fakes={FEW_APPS} />, { group: GROUP, size: "content" });
export const NamesAlike = entry("Launcher: names that begin alike", () => <Panel fakes={ALIKE_APPS} />, { group: GROUP, size: "content" });
export const NotKnown = entry("Launcher: before the apps are known", () => <Panel fakes={NOT_KNOWN} />, { group: GROUP, size: "content" });
export const OneFailed = entry("Launcher: an app that did not open", () => <Panel fakes={ONE_FAILED} />, { group: GROUP, size: "content" });
export const Sum = entry("Launcher: a sum", () => <Typed text="(3+4)/2" apps={NONE} isCopied={false} />, { group: GROUP, size: "content" });
export const SumBesideApp = entry("Launcher: a sum under an app", () => <Typed text="100%" apps={PERCENT} isCopied={false} />, { group: GROUP, size: "content" });
export const Conversion = entry("Launcher: a conversion", () => <Typed text="5 km in miles" apps={NONE} isCopied={false} />, { group: GROUP, size: "content" });
export const Copied = entry("Launcher: an answer copied", () => <Typed text="12*7" apps={NONE} isCopied />, { group: GROUP, size: "content" });
