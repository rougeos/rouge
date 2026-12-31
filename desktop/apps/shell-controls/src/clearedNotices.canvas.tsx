// T2072's design round: cleared notifications are shown again in the list itself, by a button at its
// end. The column as the desktop draws it (controlColumn.tsx) beside a stand-in of the desktop, over
// a fake of the list's controller, so that everything in it works: clear one or all, show the cleared
// ones, hide them, close the column by the clock and open it again. Every value is made up. Goes with
// the round.
import { useState, useSyncExternalStore, type FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { Button, Column, Row } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { useBattery } from "@rouge-kit/shell-db/battery";
import { useDoNotDisturb, useNoticeList, type NoticeView } from "@rouge-kit/shell-notices";
import { tiwi } from "@rouge-kit/style";
import { bluetoothFixture, fixtureHeadphones } from "./bluetoothFixture.ts";
import { ControlColumn } from "./controlColumn.tsx";
import { soundFixture } from "./soundFixture.ts";
import { useAccessibility } from "./useAccessibility.ts";
import { useBluetooth } from "./useBluetooth.ts";
import { useDarkMode } from "./useDarkMode.ts";
import { useDisplayBrightness } from "./useDisplayBrightness.ts";
import { useKeepAwake } from "./useKeepAwake.ts";
import { useSound } from "./useSound.ts";
import { useVolume } from "./useVolume.ts";
import { useWifi } from "./useWifi.ts";

//
// Types.
//

type Amount = "few" | "many" | "none";

interface Kept {
  readonly view: NoticeView;
  /** When it was cleared, as a count that grows; undefined for one that was not. */
  readonly clearedAt: number | undefined;
}

interface Table {
  readonly rows: () => readonly Kept[];
  readonly subscribe: (listener: () => void) => () => void;
  readonly clear: (ids: readonly number[]) => void;
  readonly remove: (ids: readonly number[]) => void;
}

//
// Constants.
//

const GROUP = "Desktop/Notices";

const view = (id: number, app: string, title: string, body: string, time: string): NoticeView => ({
  id, kind: "app", app: `com.example.${app}`, posted: 1_000_000 - id, appName: app, icon: undefined, title, body, time,
  actions: [], isCritical: false, isUnread: false, isOpenable: true,
});

const CURRENT: readonly NoticeView[] = [
  { ...view(1, "Messages", "Mia", "Lunch at noon? The place by the river has a table outside.", "9:41 AM"), isUnread: true },
  view(2, "Calendar", "Design review in 10 minutes", "Room 2, or join from your desk.", "9:30 AM"),
  view(3, "Sketch", "Export finished", "12 drawings are in your Exports folder.", "8:55 AM"),
];

// The latest cleared first.
const CLEARED: readonly NoticeView[] = [
  view(4, "Mail", "Invoice for March", "The studio sent the invoice you asked for.", "8:12 AM"),
  view(5, "Photos", "A new shared album", "Sam added 24 photos to Harbor weekend.", "Sat"),
  view(6, "Files", "Download finished", "handbook.pdf is in Downloads.", "Sat"),
];

const APPS = ["Messages", "Calendar", "Sketch", "Mail", "Photos", "Files", "Music", "Notes", "Tasks", "Weather", "Maps", "Podcasts"];

/** `count` notices over the apps in turn, for a list longer than the screen. */
const more = (from: number, count: number, time: string): readonly NoticeView[] =>
  Array.from({ length: count }, (_, i) =>
    view(from + i, APPS[i % APPS.length]!, `Update ${i + 1}`, "Something in your project changed since you last looked.", time));

const CASES: Readonly<Record<Amount, { readonly current: readonly NoticeView[]; readonly cleared: readonly NoticeView[] }>> = {
  few: { current: CURRENT, cleared: CLEARED },
  many: { current: [...CURRENT, ...more(100, 9, "8:40 AM")], cleared: [...CLEARED, ...more(200, 9, "Sat")] },
  none: { current: [], cleared: CLEARED },
};

//
// Props.
//

interface DesktopProps {
  readonly amount: Amount;
  readonly hasCleared: boolean;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-2
`;

const Screen = tiwi(Column)`
  w-[592px]
  h-[720px]
  bg-black
  overflow-hidden
`;

const Bar = tiwi(Row)`
  h-7
  px-4
  items-center
  justify-end
`;

const Below = tiwi(Row)`
  grow
  min-h-0
  items-stretch
`;

const Wallpaper = tiwi(Column)`
  w-[200px]
  rounded-[16px]
  corner-continuous
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
  items-center
  justify-end
  p-3
`;

const Said = tiwi.text`
  px-3
  py-1
  rounded-lg
  bg-black/60
  text-xs
  text-white
  whitespace-normal
`;

const Place = tiwi.view`
  w-[392px]
  h-full
`;

const Content = tiwi.view`
  h-full
  enter-standard-blur
  enter-delay-40
  exit-standard-blur
`;

const Note = tiwi.text`
  w-[592px]
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Data.
//

function createTable(current: readonly NoticeView[], cleared: readonly NoticeView[]): Table {
  let rows: readonly Kept[] = [
    ...current.map(v => ({ view: v, clearedAt: undefined })),
    ...cleared.map((v, i) => ({ view: v, clearedAt: -i })),
  ];
  let count = 0;
  const listeners = new Set<() => void>();
  const change = (next: readonly Kept[]) => {
    rows = next;
    listeners.forEach(listener => listener());
  };
  return {
    rows: () => rows,
    subscribe: listener => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    clear: ids => {
      count += 1;
      change(rows.map(row => (ids.includes(row.view.id) && row.clearedAt === undefined ? { ...row, clearedAt: count } : row)));
    },
    remove: ids => change(rows.filter(row => !ids.includes(row.view.id))),
  };
}

/** By app, in the order given: the group with the first of them first. */
function grouped(views: readonly NoticeView[]): NoticeView[][] {
  const groups = new Map<string, NoticeView[]>();
  for (const v of views) {
    groups.set(v.app, [...(groups.get(v.app) ?? []), v]);
  }
  return [...groups.values()];
}

/** A laptop's tiles and bars, at rest, and the list over the table. */
const fakesOf = (table: Table, say: (words: string) => void): readonly Fake[] => [
  fake(useNoticeList, () => {
    const rows = useSyncExternalStore(table.subscribe, table.rows);
    return {
      groups: grouped(rows.filter(row => row.clearedAt === undefined).map(row => row.view)),
      cleared: grouped(rows.filter(row => row.clearedAt !== undefined).sort((a, b) => b.clearedAt! - a.clearedAt!).map(row => row.view)),
      // A pressed one is cleared, as its app starts.
      open: notice => {
        table.clear([notice.id]);
        say(`${notice.appName} opens`);
      },
      clear: table.clear,
      remove: table.remove,
      openSettings: () => say("Notification Settings opens"),
    };
  }),
  fake(useDoNotDisturb, () => ({ isOn: false, set: () => undefined })),
  fake(useWifi, () => ({
    shown: { kind: "joined", name: "Home", bars: 3, internet: "usual" },
    isOn: true, rows: [], isBusy: false, failure: undefined, question: undefined, setOn: () => undefined, join: () => undefined,
  })),
  fake(useBluetooth, () => bluetoothFixture([fixtureHeadphones])),
  fake(useSound, () => soundFixture({ level: 0.56 })),
  fake(useDarkMode, () => ({ isDark: true, setDark: () => undefined })),
  fake(useAccessibility, () => ({ aids: { isContrastHigh: false, isMotionReduced: false }, toggle: () => undefined, setContrastHigh: () => undefined, setMotionReduced: () => undefined })),
  fake(useBattery, () => ({ battery: { percentage: 82, state: "discharging", timeToEmpty: 3 * 3600, timeToFull: undefined } })),
  fake(useDisplayBrightness, () => ({ level: 0.75, setLevel: () => undefined })),
  fake(useVolume, () => ({ level: 0.56, setLevel: () => undefined })),
  fake(useKeepAwake, () => ({ apps: [], until: undefined, toggle: () => undefined, setStopped: () => undefined, setHour: () => undefined })),
];

//
// Component.
//

const Desktop: FC<DesktopProps> = props => {
  const { amount, hasCleared } = props;
  const [table] = useState(() => createTable(CASES[amount].current, hasCleared ? CASES[amount].cleared : []));
  const [isOpen, setIsOpen] = useState(true);
  const [said, setSaid] = useState<string | undefined>(undefined);
  const toggle = () => {
    setIsOpen(!isOpen);
    setSaid(undefined);
  };

  return (
    <Screen appearance="dark">
      <Bar role="none">
        <Button size="small" variant="light" isOpen={isOpen} testID="cleared-clock" onPress={toggle}>Sun 9:41 AM</Button>
      </Bar>
      <Below role="none">
        <Wallpaper role="none">{said ? <Said>{said}</Said> : null}</Wallpaper>
        <Place role="none">
          {isOpen ? (
            <Content role="none">
              <Fakes fakes={fakesOf(table, setSaid)}>
                <ControlColumn isTakingFocus={false} testID="cleared-column" onClose={() => setIsOpen(false)} />
              </Fakes>
            </Content>
          ) : null}
        </Place>
      </Below>
    </Screen>
  );
};

const Round: FC = () => {
  const k = useKnobs({ notifications: knob<Amount>("few", ["few", "many", "none"]), clearedOnes: knob(true) });
  return (
    <Page>
      <Note>Press the clock to close the column, and again to open it.</Note>
      <Desktop key={`${k.notifications}-${k.clearedOnes}`} amount={k.notifications} hasCleared={k.clearedOnes} />
    </Page>
  );
};

export const ClearedNotices = entry("Notifications: show recently cleared", () => <Round />, { group: GROUP, padding: 16, background: "sunken" as const, size: [624, 776] });
