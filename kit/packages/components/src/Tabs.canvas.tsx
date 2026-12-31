// Tabs (T2814): a window to try them in. Add, close and select; switch between a session with
// several tabs and one with a single tab (the whole list changes at once, with no motion); narrow
// the window; reduce motion; make the window inactive. The toolbar is Terminal's: a session menu
// before the tabs and two split buttons after them.
import { useRef, useState, type Dispatch, type FC, type RefObject, type SetStateAction } from "react";
import { entry } from "@rouge-kit/canvas";
import { columns2, rows2, server, terminal } from "@rouge-kit/icons";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { fake, Fakes, realOf, useIsMotionReduced } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { IconButton } from "./iconButton.tsx";
import { JoinedButtons } from "./joinedButtons.tsx";
import { Menu } from "./menu.tsx";
import { Row } from "./row.tsx";
import { Switch } from "./switch.tsx";
import { Tabs, TabsArrangementContext, TabsTrackContext, type TabItem } from "./tabs.tsx";
import { Text as Words } from "./text.tsx";
import { Toolbar } from "./toolbar.tsx";
import { WindowFrame } from "./windowFrame.tsx";

//
// Types.
//

interface Session {
  readonly id: string;
  readonly name: Text;
  readonly tabs: readonly TabItem[];
  readonly selected: string;
}

interface Sessions {
  readonly list: readonly Session[];
  readonly current: string;
  readonly setList: Dispatch<SetStateAction<readonly Session[]>>;
  readonly setCurrent: (id: string) => void;
  readonly serial: RefObject<number>;
}

//
// Constants.
//

const tab = (id: string, title: Text): TabItem => ({ id, title, icon: terminal });

const SESSIONS: readonly Session[] = [
  { id: "several", name: t`Several Tabs`, selected: "s1", tabs: [tab("s1", t`Shell`), tab("s2", t`Server logs for the staging environment`)] },
  { id: "one", name: t`One Tab`, selected: "o1", tabs: [tab("o1", t`Shell`)] },
  {
    id: "long", name: t`Long Names`, selected: "l2",
    tabs: [
      tab("l1", t`Server logs for the staging environment`),
      tab("l2", t`A very long name that cannot fit in any tab`),
      tab("l3", t`Shell`),
    ],
  },
  {
    id: "many", name: t`Many Tabs`, selected: "m1",
    tabs: Array.from({ length: 12 }, (_, i) => {
      const number = i + 1;
      return tab(`m${number}`, t`Shell ${number}`);
    }),
  },
];

//
// Props.
//

interface WindowProps {
  readonly isReduced: boolean;
  readonly isHiddenWhenAlone: boolean;
  readonly isNarrow: boolean;
  readonly isInactive: boolean;
  /** What its elements are named by: two windows of one page may not share a name. */
  readonly name: string;
  /** What the person does in one window happens in the other. */
  readonly sessions: Sessions;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-4
  p-4
  items-start
`;

const All = tiwi(Column)`
  gap-2
  items-start
`;

const Switches = tiwi(Row)`
  gap-5
  items-center
`;

const Steps = tiwi(Row)`
  gap-2
`;

const Body = tiwi(Column)`
  flex-1
  items-center
  justify-center
  gap-2
  bg-window-content
`;

//
// Component.
//

const Terminals: FC<WindowProps> = props => {
  const { isReduced, isHiddenWhenAlone, isNarrow, isInactive, name } = props;
  const { list: sessions, current, setList: setSessions, setCurrent, serial } = props.sessions;
  const session = sessions.find(item => item.id === current) ?? sessions[0];
  const change = (next: Partial<Session>) => {
    setSessions(list => list.map(item => item.id === session.id ? { ...item, ...next } : item));
  };
  const add = () => {
    const number = ++serial.current;
    const id = `${session.id}-new-${number}`;
    // A number no tab of this session has had.
    const count = SESSIONS.find(item => item.id === session.id)!.tabs.length + number;
    change({ tabs: [...session.tabs, tab(id, t`Shell ${count}`)], selected: id });
  };
  const close = (id: string, next: string | undefined) => {
    change({
      tabs: session.tabs.filter(item => item.id !== id),
      selected: id === session.selected && next ? next : session.selected,
    });
  };
  const chosen = session.tabs.find(item => item.id === session.selected);
  // The app selects a tab itself, as its Control-Tab would.
  const step = (by: number) => {
    const at = session.tabs.findIndex(item => item.id === session.selected);
    change({ selected: session.tabs[(at + by + session.tabs.length) % session.tabs.length].id });
  };
  return (
    <WindowFrame title={t`Terminal`} layout="unified" width={isNarrow ? 560 : 860} height={150} isActive={!isInactive}
      testID={`${name}-window`}
      toolbar={
        <Toolbar label={t`Terminal`}>
          <Menu label={t`Sessions`} testID={`${name}-sessions`}
            entries={sessions.map(item => ({ value: item.id, label: item.name, isChecked: item.id === session.id }))}
            trigger={<Button icon={server} testID={`${name}-session`}>{session.name}</Button>}
            onAction={setCurrent} />
          <Tabs label={t`Tabs`} tabs={session.tabs} selected={session.selected} isHiddenWhenAlone={isHiddenWhenAlone} testID={name}
            onSelect={id => change({ selected: id })} onClose={session.tabs.length > 1 ? close : undefined} onNew={add} />
          <JoinedButtons label={t`Split Pane`}>
            <IconButton label={t`Split Right`} icon={columns2} testID={`${name}-split-right`} />
            <IconButton label={t`Split Below`} icon={rows2} testID={`${name}-split-below`} />
          </JoinedButtons>
        </Toolbar>
      }>
      <Body role="none">
        {chosen ? <Words role="heading" testID={`${name}-content`}>{chosen.title}</Words> : undefined}
        <Steps role="none">
          <Button testID={`${name}-previous`} onPress={() => step(-1)}>{t`Previous Tab`}</Button>
          <Button testID={`${name}-next`} onPress={() => step(1)}>{t`Next Tab`}</Button>
        </Steps>
        {isReduced ? <Words><Tr>Reduced motion is on.</Tr></Words> : undefined}
      </Body>
    </WindowFrame>
  );
};

const Demo: FC<{ readonly defaultSession?: string; readonly isInitiallyNarrow?: boolean; readonly isInactive?: boolean }> = props => {
  const { defaultSession, isInitiallyNarrow, isInactive } = props;
  const [list, setList] = useState(SESSIONS);
  const [current, setCurrent] = useState(defaultSession ?? "several");
  const serial = useRef(0);
  const sessions = { list, current, setList, setCurrent, serial };
  const [isNarrow, setNarrow] = useState(!!isInitiallyNarrow);
  const [isReduced, setReduced] = useState(false);
  const [isHidden, setHidden] = useState(false);
  const [hasTrack, setTrack] = useState(false);
  const [isClosePlain, setClosePlain] = useState(false);
  const [isDimmed, setDimmed] = useState(!!isInactive);
  const all = (
    <TabsTrackContext.Provider value={hasTrack}>
      <All role="none">
        <Words>{t`A: Icon Centered`}</Words>
        <TabsArrangementContext.Provider value="centered">
          <Terminals isReduced={isReduced} isHiddenWhenAlone={isHidden} isNarrow={isNarrow} isInactive={isDimmed}
            name="tabs" sessions={sessions} />
        </TabsArrangementContext.Provider>
        <Words>{t`B: Icon at the Left`}</Words>
        <TabsArrangementContext.Provider value="iconAtStart">
          <Terminals isReduced={isReduced} isHiddenWhenAlone={isHidden} isNarrow={isNarrow} isInactive={isDimmed}
            name="leading" sessions={sessions} />
        </TabsArrangementContext.Provider>
        <Words>{t`C: Icon at the Left, Close at the Right`}</Words>
        <TabsArrangementContext.Provider value="closeAtEnd">
          <Terminals isReduced={isReduced} isHiddenWhenAlone={isHidden} isNarrow={isNarrow} isInactive={isDimmed}
            name="trailing" sessions={sessions} />
        </TabsArrangementContext.Provider>
        <Words>{t`D: Icon at the Left, Close at the Right, No Hover`}</Words>
        <TabsArrangementContext.Provider value={isClosePlain ? "noHoverPlain" : "noHover"}>
          <Terminals isReduced={isReduced} isHiddenWhenAlone={isHidden} isNarrow={isNarrow} isInactive={isDimmed}
            name="still" sessions={sessions} />
        </TabsArrangementContext.Provider>
      </All>
    </TabsTrackContext.Provider>
  );
  return (
    <Page role="none">
      <Switches role="none">
        <Switch isChecked={isNarrow} testID="tabs-narrow" onChange={setNarrow}>{t`Narrow Window`}</Switch>
        <Switch isChecked={isReduced} testID="tabs-reduced" onChange={setReduced}>{t`Reduce Motion`}</Switch>
        <Switch isChecked={isHidden} testID="tabs-hide" onChange={setHidden}>{t`Hide a Lone Tab`}</Switch>
        <Switch isChecked={isDimmed} testID="tabs-inactive" onChange={setDimmed}>{t`Inactive Window`}</Switch>
        <Switch isChecked={hasTrack} testID="tabs-track" onChange={setTrack}>{t`Track Behind the Tabs`}</Switch>
        <Switch isChecked={isClosePlain} testID="tabs-plain-close" onChange={setClosePlain}>{t`Plain Close Button`}</Switch>
      </Switches>
      {/* Always faked, so that the switch does not start the window over. */}
      <Fakes fakes={[fake(useIsMotionReduced, function useFakeMotionReduced() {
        const isSet = realOf(useIsMotionReduced)();
        return isReduced || isSet;
      })]}>{all}</Fakes>
    </Page>
  );
};

//
// Entries.
//

export const TabsEntry = entry("Tabs", () => <Demo />, { group: "Components/Tabs", size: "content", background: "sunken" });
