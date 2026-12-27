// T2072's design round: where a cleared notification is found for a little longer. The column as
// the desktop draws it (controlColumn.tsx) beside a stand-in of the cropped desktop, over a fake of
// the list's controller, so that everything in it works: clear one or all, find them, press one, go
// back, close the column by the clock and open it again. The picker under the picture switches
// between the two places of the way in. Every value is made up. Goes with the round.
import { useState, useSyncExternalStore, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Button, Column, Row, SegmentedControl } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { useDoNotDisturb, useNoticeList, type NoticeListController, type NoticeView } from "@rouge-kit/shell-notices";
import { tiwi } from "@rouge-kit/style";
import { ControlColumn } from "./controlColumn.tsx";
import { useAccessibility } from "./useAccessibility.ts";
import { useBatteryTile } from "./useBatteryTile.ts";
import { useDarkMode } from "./useDarkMode.ts";
import { useDisplayBrightness } from "./useDisplayBrightness.ts";
import { useKeepAwake } from "./useKeepAwake.ts";
import { useVolume } from "./useVolume.ts";

//
// Types.
//

type WayIn = NoticeListController["wayIn"];
type Case = "some" | "none" | "all" | "thirty" | "long";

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

// Each app's own words. Today is Sunday, 9:41 AM, as the bar's clock says; a time of another day is
// its name.
const APPS = {
  Messages: [["Mia", "Lunch at noon? The place by the river has a table outside, and Ben would come too."], ["Ben", "Running ten minutes late, start without me."], ["Harbor weekend", "Sam: who is bringing the tent?"]],
  Mail: [["Invoice for March", "The studio sent the invoice you asked for."], ["Your tickets", "Two seats for Friday, row 8. Show them at the door."], ["Re: Floor plan", "Looks good to me, with one question about the stairs."]],
  Calendar: [["Design review in 10 minutes", "Room 2, or join from your desk."], ["Dentist tomorrow", "Monday at 8:30, Harbor Street."], ["Invitation from Sam", "Planning, Tuesday from 2 to 3 PM."]],
  Photos: [["A new shared album", "Sam added 24 photos to Harbor weekend."], ["Import finished", "186 photos came from the camera."], ["A comment on your photo", "Mia: where was this taken?"]],
  Files: [["Copy finished", "1.2 GB were copied to the drive."], ["Download finished", "handbook.pdf is in Downloads."], ["Shared with you", "Ben shared the folder Site photos."]],
  Music: [["Playlist updated", "Mia added 3 songs to Road trip."], ["New from Evening Tide", "The album Harbor Lights is out."]],
  Notes: [["Reminder", "Water the plants before you leave."], ["Shared note changed", "Sam edited Packing list."]],
  Tasks: [["Due today", "Send the drawings to the builder."], ["Assigned to you", "Ben asks you to check the budget."]],
  Weather: [["Rain from 3 PM", "Take a coat if you go out this afternoon."], ["Wind warning", "Strong wind on the coast tonight."]],
  Maps: [["Time to leave", "25 minutes to Harbor Street with the traffic now."], ["Road closed", "The bridge is closed until Friday."]],
  Podcasts: [["New episode", "Old Towns, part 4: the lighthouse."], ["Download finished", "3 episodes are ready for the train."]],
  Sketch: [["Export finished", "12 drawings are in your Exports folder."], ["A new comment", "Mia commented on Entrance, version 3."]],
} as const;

type App = keyof typeof APPS;

const view = (id: number, app: string, title: string, body: string, time: string): NoticeView => ({
  id, kind: "app", app: `com.example.${app}`, posted: 1_000_000 - id, appName: app, icon: undefined, title, body, time,
  actions: [], isCritical: false, isUnread: false, isOpenable: true,
});

/** The `n`th of an app's notices. */
const of = (id: number, app: App, n: number, time: string): NoticeView => {
  const [title, body] = APPS[app][n % APPS[app].length]!;
  return view(id, app, title, body, time);
};

const live = (v: NoticeView): Kept => ({ view: v, clearedAt: undefined });
const cleared = (v: NoticeView, clearedAt: number): Kept => ({ view: v, clearedAt });

const SOME: readonly Kept[] = [
  live({ ...of(1, "Messages", 0, "9:41 AM"), isUnread: true }),
  live(of(2, "Calendar", 0, "9:30 AM")),
  live(of(3, "Sketch", 0, "8:55 AM")),
  cleared(of(4, "Mail", 0, "8:12 AM"), 3),
  cleared(of(5, "Photos", 0, "Sat"), 2),
  cleared(of(6, "Files", 0, "Thu"), 1),
];

/** Thirty over every app, each app's own notices in turn. */
const many = (from: number, time: (i: number) => string): readonly NoticeView[] => {
  const apps = Object.keys(APPS) as App[];
  return Array.from({ length: 30 }, (_, i) => of(from + i, apps[i % apps.length]!, Math.floor(i / apps.length), time(i)));
};

const LONG_TITLE = "Quarterly planning for the harbor project moved to Thursday afternoon";
const LONG_BODY = "Please read the three attached drafts before then, the second one in particular, since the budget in it has changed twice since the last time we met about it.";

const CASES: Readonly<Record<Case, readonly Kept[]>> = {
  some: SOME,
  none: SOME.filter(row => row.clearedAt === undefined),
  all: SOME.map((row, i) => cleared(row.view, 10 - i)),
  // Thirty of each, so that both lists are longer than the screen.
  thirty: [
    ...many(1, i => `${9 - Math.floor(i / 12)}:${40 - (i % 12) * 3} AM`).map(live),
    ...many(31, i => (i < 20 ? `${8 - Math.floor(i / 10)}:${50 - (i % 10) * 4} AM` : i < 28 ? "Sat" : "Thu")).map((v, i) => cleared(v, 30 - i)),
  ],
  long: [
    live(view(1, "Harbor Planning and Scheduling Assistant", LONG_TITLE, LONG_BODY, "9:12 AM")),
    cleared(view(2, "Mail", LONG_TITLE, LONG_BODY, "8:40 AM"), 2),
    cleared(view(3, "Messages", "Mia", "", "Sat"), 1),
    cleared(view(4, "Files", "Unbrokenfilenameofaveryimportantdocumentfinalversion2.pdf", "Downloaded.", "Thu"), 3),
  ],
};

const CASE_OPTIONS: readonly { readonly value: Case; readonly label: string }[] = [
  { value: "some", label: "Some Cleared" },
  { value: "none", label: "Nothing Cleared" },
  { value: "all", label: "All Cleared" },
  { value: "thirty", label: "Thirty" },
  { value: "long", label: "Long Texts" },
];

const WAY_OPTIONS: readonly { readonly value: WayIn; readonly label: string }[] = [
  { value: "end", label: "A: Under the List" },
  { value: "heading", label: "B: In the Heading" },
];

const ABOUT: Readonly<Record<WayIn, string>> = {
  end: "A (proposed): a row under the last notice, only when something was cleared. Nothing new above the list, and right where you are after Clear All. With many notices it is a scroll away.",
  heading: "B: a clock button beside Clear All, only when something was cleared. In reach at any length, but an icon to learn, and there on most days.",
};

const PRESSED = "One you pressed is found there too. One that went after its week is not: nobody cleared it.";

//
// Props.
//

interface DesktopProps {
  readonly wayIn: WayIn;
  readonly start: Case;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

const Screen = tiwi(Column)`
  w-[812px]
  h-[900px]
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

// The wallpaper in its rounded area, cropped from the end by the column.
const Wallpaper = tiwi(Column)`
  w-[420px]
  rounded-[16px]
  corner-continuous
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
  items-center
  justify-end
  pb-6
`;

const Said = tiwi.text`
  px-3
  py-1
  rounded-lg
  bg-black/60
  text-xs
  text-white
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

const Picker = tiwi(Row)`
  flex-wrap
  items-center
  gap-3
`;

const Note = tiwi.text`
  w-[812px]
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Data.
//

function createTable(initial: readonly Kept[]): Table {
  let rows = initial;
  let count = 100;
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
const fakesOf = (table: Table, wayIn: WayIn, onOpen: (notice: NoticeView) => void): readonly Fake[] => [
  fake(useNoticeList, () => {
    const rows = useSyncExternalStore(table.subscribe, table.rows);
    return {
      groups: grouped(rows.filter(row => row.clearedAt === undefined).map(row => row.view)),
      cleared: grouped(rows.filter(row => row.clearedAt !== undefined).sort((a, b) => b.clearedAt! - a.clearedAt!).map(row => row.view)),
      wayIn,
      // A pressed one is cleared, as its app starts.
      open: notice => {
        table.clear([notice.id]);
        onOpen(notice);
      },
      clear: table.clear,
      remove: table.remove,
    };
  }),
  fake(useDoNotDisturb, () => ({ isOn: false, set: () => undefined })),
  fake(useDarkMode, () => ({ isDark: true, setDark: () => undefined })),
  fake(useAccessibility, () => ({ aids: { isContrastHigh: false, isMotionReduced: false }, toggle: () => undefined, setContrastHigh: () => undefined, setMotionReduced: () => undefined })),
  fake(useBatteryTile, () => ({ battery: { isPresent: true, percentage: 82, state: "discharging", timeToEmpty: 3 * 3600, timeToFull: undefined, health: 96, chargeCycles: 120, warning: "none" } })),
  fake(useDisplayBrightness, () => ({ level: 0.75, setLevel: () => undefined })),
  fake(useVolume, () => ({ level: 0.56, setLevel: () => undefined })),
  fake(useKeepAwake, () => ({ apps: [], until: undefined, toggle: () => undefined, setStopped: () => undefined, setHour: () => undefined })),
];

//
// Component.
//

const Desktop: FC<DesktopProps> = props => {
  const { wayIn, start } = props;
  const [table] = useState(() => createTable(CASES[start]));
  const [isOpen, setIsOpen] = useState(true);
  const [said, setSaid] = useState<string | undefined>(undefined);
  const toggle = () => {
    setIsOpen(!isOpen);
    setSaid(undefined);
  };
  // What the app of the first notice shown would do: take it back.
  const takeBack = () => {
    const rows = table.rows();
    const first = rows.find(row => row.clearedAt !== undefined) ?? rows[0];
    if (first) {
      table.remove([first.view.id]);
      setSaid(`${first.view.appName} took back “${first.view.title}”`);
    }
  };

  return (
    <Page>
      <Screen appearance="dark">
        <Bar role="none">
          <Button size="small" variant="light" isOpen={isOpen} testID="cleared-clock" onPress={toggle}>Sun 9:41 AM</Button>
        </Bar>
        <Below role="none">
          <Wallpaper role="none">{said ? <Said>{said}</Said> : null}</Wallpaper>
          <Place role="none">
            {isOpen ? (
              <Content role="none">
                <Fakes fakes={fakesOf(table, wayIn, notice => setSaid(`${notice.appName} opens`))}>
                  <ControlColumn
                    isTakingFocus={false}
                    testID="cleared-column"
                    onClose={() => setIsOpen(false)}
                  />
                </Fakes>
              </Content>
            ) : null}
          </Place>
        </Below>
      </Screen>
      <Picker role="none">
        <Button size="small" testID="cleared-take-back" onPress={takeBack}>An App Takes One Back</Button>
      </Picker>
    </Page>
  );
};

const Round: FC = () => {
  const k = useKnobs({ wayIn: knob<WayIn>("end", ["end", "heading"]), start: knob<Case>("some", ["some", "none", "all", "thirty", "long"]) });
  return (
    <Page>
      <Picker role="none">
        <SegmentedControl label="Way in" options={WAY_OPTIONS} value={k.wayIn} size="small" testID="cleared-way" onChange={wayIn => setKnobs({ wayIn })} />
        <SegmentedControl label="Start with" options={CASE_OPTIONS} value={k.start} size="small" testID="cleared-case" onChange={start => setKnobs({ start })} />
      </Picker>
      <Note>{ABOUT[k.wayIn]}</Note>
      <Note>{PRESSED}</Note>
      <Desktop key={k.start} wayIn={k.wayIn} start={k.start} />
    </Page>
  );
};

export const ClearedNotices = entry("Notifications: cleared ones", () => <Round />, { group: GROUP, padding: 24, background: "sunken" as const, size: [860, 1120] });
