// The app of the tabs' behaviour part (test/tabs.py, T2814): one row of tabs whose list, and what
// the app does when a tab is asked to close, the script sets with the buttons below it. What the
// control asked for is in `out-log`.
import { useRef, useState } from "react";
import { terminal } from "@rouge-kit/icons";
import { fake, Fakes, realOf, render, useIsMotionReduced } from "@rouge-kit/react";
import { Button, Column, Dialog, Row, Tabs, Text, type TabItem } from "../../src/index.ts";

const tab = (id: string, title: string): TabItem => ({ id, title, icon: terminal });
const numbered = (count: number) => Array.from({ length: count }, (_, i) => tab(`m${i + 1}`, `Shell ${i + 1}`));

const SETS: Record<string, readonly TabItem[]> = {
  five: [1, 2, 3, 4, 5].map(n => tab(`t${n}`, `Shell ${n}`)),
  two: [tab("t1", "Shell 1"), tab("t2", "Shell 2")],
  one: [tab("t1", "Shell 1")],
  many: numbered(14),
  names: [
    tab("long", "Server logs for the staging environment, read since this morning"),
    tab("empty", ""),
    tab("emoji", "🚀 deploy 👩‍👩‍👧‍👦 🇫🇷"),
    tab("hebrew", "שרת הבדיקות"),
    tab("mixed", "ssh שרת:22"),
  ],
};

// What closing does: "now" the app takes the tab away; "keeps" it says no; "asks" it takes it away
// once the person agrees in a dialog; "later" after 700 ms.
type Closing = "now" | "keeps" | "asks" | "later";

const App = () => {
  const [tabs, setTabs] = useState(SETS.five);
  const [selected, setSelected] = useState("t1");
  const [closing, setClosing] = useState<Closing>("now");
  const [asked, setAsked] = useState<{ readonly id: string; readonly next: string | undefined }>();
  const [isReduced, setReduced] = useState(false);
  const [isHidden, setHidden] = useState(false);
  const [log, setLog] = useState<readonly string[]>([]);
  const serial = useRef(0);
  const say = (line: string) => setLog(list => [...list, line]);
  const remove = (id: string, next: string | undefined) => {
    setTabs(list => list.filter(item => item.id !== id));
    setSelected(current => current === id && next ? next : current);
  };
  const choose = (name: string) => {
    setTabs(SETS[name]);
    setSelected(SETS[name][0].id);
  };
  return (
    <Fakes fakes={[fake(useIsMotionReduced, function useFakeMotionReduced() {
      const isSet = realOf(useIsMotionReduced)();
      return isReduced || isSet;
    })]}>
      <Column className="p-3 gap-3 w-full h-full bg-window-content">
        <Row role="none" testID="bar">
          <Tabs label="Sessions" tabs={tabs} selected={selected} isHiddenWhenAlone={isHidden} testID="tabs"
            onSelect={id => {
              say(`select ${id}`);
              setSelected(id);
            }}
            onClose={(id, next) => {
              say(`close ${id} ${next ?? "-"}`);
              if (closing === "now") {
                remove(id, next);
              } else if (closing === "asks") {
                setAsked({ id, next });
              } else if (closing === "later") {
                setTimeout(() => remove(id, next), 700);
              }
            }}
            onNew={() => {
              say("new");
              const id = `n${++serial.current}`;
              setTabs(list => [...list, tab(id, `New ${serial.current}`)]);
              setSelected(id);
            }} />
        </Row>
        <Row role="none" className="gap-2 flex-wrap">
          {Object.keys(SETS).map(name => <Button key={name} testID={`set-${name}`} onPress={() => choose(name)}>{name}</Button>)}
        </Row>
        <Row role="none" className="gap-2 flex-wrap">
          {(["now", "keeps", "asks", "later"] as const).map(name => (
            <Button key={name} testID={`closing-${name}`} onPress={() => setClosing(name)}>{name}</Button>
          ))}
          <Button testID="reduced" onPress={() => setReduced(value => !value)}>Motion</Button>
          <Button testID="hidden" onPress={() => setHidden(value => !value)}>Lone</Button>
          <Button testID="select-last" onPress={() => setSelected(tabs[tabs.length - 1].id)}>Last</Button>
          <Button testID="select-first" onPress={() => setSelected(tabs[0].id)}>First</Button>
          <Button testID="clear" onPress={() => setLog([])}>Clear</Button>
        </Row>
        <Text aria-label={`out-selected=${selected}`} testID="out-selected">{selected}</Text>
        <Text aria-label={`out-log=${log.join(";")}`} testID="out-log">{log.join("; ")}</Text>
        {asked ? (
          <Dialog title="End the Program?" confirmLabel="End" testID="ask" onCancel={() => setAsked(undefined)}
            onConfirm={() => {
              remove(asked.id, asked.next);
              setAsked(undefined);
            }} />
        ) : undefined}
      </Column>
    </Fakes>
  );
};

render(<App />);
