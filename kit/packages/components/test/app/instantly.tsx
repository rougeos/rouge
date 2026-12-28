// Changes made with `instantly` beside ordinary ones (test/instantly.py). Two windows, `a` the app's
// first and `b`, each with three boxes on the same spring; in a program of the desktop's (KIT_SHELL) they
// are two shell surfaces:
//
// - `moved-ID` is given its width with `instantly`, `beside-ID` with an ordinary change;
// - `inside-ID` stands in `moved-ID`, and has the ordinary width too.
//
// A fourth, `stir-ID`, is there to have something moving: a window that draws one frame after another
// takes what comes between two of them together.
//
// A socket at SEVERAL_SOCK takes one JSON line and answers `{}`: {"cmd":"go","id":"a","how":HOW,"to":300}
// changes them, with HOW one of
//
//   alone      `moved` alone
//   before     the ordinary change, and then `moved` in a batch of its own, with nothing between them
//   after      `moved`, and then an ordinary batch in the same way
//   ordinary   the ordinary change alone
//   moves      `moved` alone, by an ordinary change
//   stir       `stir` to its other width
//   one        the ordinary change and then `moved`, in one handler
//   turned     `moved` and then the ordinary change, in one handler
//   grown      as `one`, and with `moved` the window's list grows to show four times the rows, which it
//              does not know until it is laid out: the renderer runs the view again for the same commit
//   short      the list back to its first height, at once
//
// A press of `one-ID` or `turned-ID` does the last two as a person's press does. Both change every width
// to 300 and back.
//
// SEVERAL_IDS are the windows it opens with.
import { rmSync } from "node:fs";
import { createServer } from "node:net";
import { useEffect, useLayoutEffect, useRef, useState, type FC } from "react";
import { Button, Column } from "@rouge-kit/components";
import { instantly, native, render, ShellSurface, VirtualList, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface ContentProps {
  readonly id: string;
}

//
// Style.
//

const Page = tiwi(Column)`
  items-start
  gap-2
  p-4
`;

const Moved = tiwi.view`
  h-5
  bg-fill-3
  spring-smooth
`;

const Beside = tiwi(Moved)`
  h-3
`;

const Listed = tiwi.view`
  w-full
`;

const Row = tiwi.view`
  h-5
  w-full
`;

//
// Component.
//

const FROM = 100;
const TO = 300;
const SHORT = 30;
const GROWN = 120;
const ROWS = Array.from({ length: 200 }, (_, i) => i);

const go: Record<string, (how: string, to: number) => void> = {};

const Content: FC<ContentProps> = props => {
  const { id } = props;
  const [moved, setMoved] = useState(FROM);
  const [ordinary, setOrdinary] = useState(FROM);
  const [stir, setStir] = useState(FROM);
  const [listed, setListed] = useState(SHORT);
  const next = useRef<(() => void) | undefined>(undefined);
  // The ordinary change is committed, and its batch goes at the end of this microtask.
  useLayoutEffect(() => {
    const then = next.current;
    next.current = undefined;
    if (then) queueMicrotask(then);
  }, [ordinary]);

  const change = (how: string, to: number) => {
    const move = () => instantly(() => setMoved(to));
    if (how === "alone") move();
    if (how === "ordinary") setOrdinary(to);
    if (how === "moves") setMoved(to);
    if (how === "stir") setStir((now) => FROM + TO - now);
    if (how === "before") {
      next.current = move;
      setOrdinary(to);
    }
    if (how === "after") {
      move();
      queueMicrotask(() => native.setValue("nothing is bound to it", performance.now()));
    }
    if (how === "one") {
      setOrdinary(to);
      move();
    }
    if (how === "turned") {
      move();
      setOrdinary(to);
    }
    if (how === "grown") {
      setOrdinary(to);
      instantly(() => {
        setMoved(to);
        setListed(GROWN);
      });
    }
    if (how === "short") instantly(() => setListed(SHORT));
  };
  useEffect(() => { go[id] = change; });
  const other = moved === FROM ? TO : FROM;

  return (
    <Page>
      <Moved role="none" testID={`moved-${id}`} style={{ w: moved }}>
        <Beside role="none" testID={`inside-${id}`} style={{ w: ordinary }} />
      </Moved>
      <Beside role="none" testID={`beside-${id}`} style={{ w: ordinary }} />
      <Beside role="none" testID={`stir-${id}`} style={{ w: stir }} />
      <Listed role="none" style={{ h: listed }}>
        <VirtualList items={ROWS} rowHeight={20} className="h-full w-full" getKey={(i) => i} renderRow={() => <Row role="none" />} />
      </Listed>
      <Button testID={`one-${id}`} onPress={() => change("one", other)}>One</Button>
      <Button testID={`turned-${id}`} onPress={() => change("turned", other)}>Turned</Button>
    </Page>
  );
};

const IDS = (process.env.SEVERAL_IDS ?? "a").split(",");

const Windows: FC = () => IDS.map((id) => (
  <Window key={id} id={id} title={`Window ${id}`} initialSize={{ width: 420, height: 300 }} onClose={() => {}}>
    <Content id={id} />
  </Window>
));

const Surfaces: FC = () => IDS.map((id, index) => (
  <ShellSurface key={id} name={id} level="aboveWindows" edge={index === 0 ? "top" : "bottom"} thickness={240}>
    <Content id={id} />
  </ShellSurface>
));

const SOCK = process.env.SEVERAL_SOCK ?? "";
rmSync(SOCK, { force: true });
createServer((c) => {
  c.once("data", (d) => {
    const { id, how, to } = JSON.parse(String(d));
    go[id]!(how, to);
    c.end("{}\n");
  });
}).listen(SOCK);

render(process.env.KIT_SHELL === "1" ? <Surfaces /> : <Windows />);
