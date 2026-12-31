// A page that changes its language while it runs (test/language.py; T2957): every kind of text, and
// with it what a person typed, chose and scrolled to. The words kept in constants are messages, which
// is how an app keeps a text; `Greeting` is memoized and makes its text at once, which follows too.
import { memo, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { formatDate, formatSize, formatTime, plural, setLanguage, t, Tr, Plural } from "@rouge-kit/intl";
import { command, CommandWindow, defineShortcuts, item, submenu, useCommandHandler, useCommandRegistry, type MenuBarMenu } from "@rouge-kit/commands";
import { Button, Checkbox, Column, CrossFade, IconGrid, List, Row, SegmentedControl, Sidebar, Table, TextInput, type ListItem, type SidebarSection, type TableColumn } from "../../../src/index.ts";
import { folder } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const MOMENT = new Date(Date.UTC(2026, 0, 15, 16, 40));

const STEPS: readonly ListItem[] = Array.from({ length: 30 }, (_, i) => {
  const number = i + 1;
  return { id: `${number}`, title: t`Step ${number}`, accessory: number === 30 ? t`last` : undefined };
});

interface Disk {
  readonly id: string;
  readonly saved: Date;
  readonly bytes: number;
}

const DISKS: readonly Disk[] = [{ id: "one", saved: MOMENT, bytes: 15_400_000_000 }, { id: "two", saved: new Date(Date.UTC(2026, 2, 3)), bytes: 812_000 }];

const COLUMNS: readonly TableColumn<Disk>[] = [
  { id: "saved", title: t`Saved`, value: disk => formatDate(disk.saved, { weekday: "long", month: "long", day: "numeric" }, "UTC") },
  { id: "size", title: t`Size`, value: disk => formatSize(disk.bytes) },
];

const PLACES: readonly SidebarSection[] = [{ id: "places", title: t`Places`, items: [{ id: "home", label: t`Home`, icon: folder }, { id: "music", label: t`Music`, icon: folder }] }];

const PICTURES: readonly string[] = ["a", "b"];

const Create = command("folder.create", { title: t`New Folder` });
const KEYMAP = defineShortcuts([Create], { "folder.create": "Mod+N" });
const MENUS: readonly MenuBarMenu[] = [{ title: t`File`, items: [submenu(t`Recent`, [item(Create)])] }];

//
// Props.
//

interface GreetingProps<Id extends string> {
  readonly testID: Id;
}

//
// Style.
//

const Page = tiwi(Row)`
  gap-6
  p-6
  w-full
  h-full
  bg-surface-1
  items-start
`;

const Side = tiwi(Column)`
  gap-3
  w-80
`;

const Line = tiwi.text`
  text-sm
`;

const Box = tiwi.view`
  h-40
  flex
  flex-col
`;

//
// Component.
//

function GreetingBody<Id extends string>(props: GreetingProps<Id>) {
  const { testID } = props;
  return <Line testID={testID}>{t.string`Good morning`}</Line>;
}

// Its props never change: only the language makes it render again.
const Greeting = memo(GreetingBody) as typeof GreetingBody;

const Handlers: FC = () => {
  useCommandHandler(Create, () => {});
  return undefined;
};

const App: FC = () => {
  const registry = useCommandRegistry(KEYMAP, MENUS);
  const [look, setLook] = useState<"light" | "dark">("light");
  const [isAgreed, setIsAgreed] = useState(false);
  const [left, setLeft] = useState(3);
  const date = formatDate(MOMENT, { weekday: "long", month: "long", day: "numeric", year: "numeric" }, "UTC");
  const time = formatTime(MOMENT, "UTC");

  // The time from the call to the end of the commit that follows it, in the program's own log.
  const change = (...languages: readonly string[]) => () => {
    const from = performance.now();
    languages.forEach(language => setLanguage(language));
    queueMicrotask(() => console.log(JSON.stringify({ event: "language-drawn", ms: performance.now() - from })));
  };

  return (
    <CommandWindow registry={registry}>
      <Handlers />
      <Page>
        <Side>
          <Row>
            <Button testID="lang-en" onPress={change("en")}>EN</Button>
            <Button testID="lang-de" onPress={change("de")}>DE</Button>
            <Button testID="lang-ja" onPress={change("ja")}>JA</Button>
            <Button testID="lang-sv" onPress={change("sv")}>SV</Button>
            <Button testID="lang-twice" onPress={change("ja", "de")}>JA, DE</Button>
          </Row>
          <Line testID="welcome"><Tr>Welcome to your computer</Tr></Line>
          <Line testID="left"><Tr><Plural value={left} one="# step left" other="# steps left" /></Tr></Line>
          <Line testID="files">{t.string`${plural(left, { one: "# file waits", other: "# files wait" })}`}</Line>
          <Greeting testID="greeting" />
          <Line testID="date">{date}</Line>
          <Line testID="time">{time}</Line>
          <CrossFade testID="ready">{t.string`Ready to start`}</CrossFade>
          <TextInput testID="name" label={t`Your name`} placeholder={t`Type your name`} />
          <TextInput testID="second" label={t`Computer name`} placeholder={t`A name for this computer`} />
          <SegmentedControl testID="look" label={t`Appearance`} value={look} onChange={setLook} options={[{ value: "light", label: t`Light` }, { value: "dark", label: t`Dark` }]} />
          <Checkbox testID="agree" label={t`Keep the computer up to date`} isChecked={isAgreed} onChange={setIsAgreed} />
          <Button testID="fewer" onPress={() => setLeft(1)}><Tr>One step less</Tr></Button>
        </Side>
        <Side>
          <Box><List testID="steps" label={t`Steps`} items={STEPS} /></Box>
          <Box><Table testID="disks" label={t`Disks`} rows={DISKS} rowKey={disk => disk.id} columns={COLUMNS} /></Box>
          <Box><Sidebar testID="places" label={t`Places`} sections={PLACES} /></Box>
          <Box><IconGrid testID="pictures" label={t`Pictures`} items={PICTURES} itemKey={id => id} title={id => t.string`Picture ${id}`} icon={() => folder} /></Box>
        </Side>
      </Page>
    </CommandWindow>
  );
};

render(<App />);
