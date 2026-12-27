// Columns in a strip that scrolls sideways, for the check of `native.reveal`, `native.focusFirst`
// and `native.show` at a sideways area's two ends (test/scroll_into_view.py, T779). A column holds
// a title and a box that takes the focus, as a file browser's column holds its list; every fourth
// one has nothing that can take it. Below it, the same strip far down an area that scrolls up and
// down, for a move along both axes.
import { useLayoutEffect, useRef, useState, type FC } from "react";
import { native, render, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "../../src/index.ts";

//
// Constants.
//

const FIRST = 7;
const CELLS = [0, 1, 2, 3, 4, 5];
/** A column whose number leaves this rest has only its title. */
const hasStop = (n: number) => n % 4 !== 3;

//
// Style.
//

const Layout = tiwi(Column)`
  gap-3
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Buttons = tiwi(Row)`
  flex-wrap
  gap-1
`;

const Button = tiwi.view`
  w-16
  h-6
  bg-gray-300
`;

const Strip = tiwi.scroll`
  w-[400px]
  h-[160px]
`;

const Pane = tiwi(Column)`
  gap-2
  w-[150px]
  h-[140px]
  shrink-0
  bg-gray-200
`;

const Title = tiwi.text`
  h-5
  text-sm
`;

const Stop = tiwi.view`
  w-[120px]
  h-[60px]
  bg-gray-400
`;

const Tall = tiwi.scroll`
  w-[400px]
  h-[160px]
`;

const Spacer = tiwi.view`
  w-10
  h-[400px]
  shrink-0
`;

//
// Component.
//

const App: FC = () => {
  const [count, setCount] = useState(FIRST);
  const [focused, setFocused] = useState("none");
  const [answer, setAnswer] = useState("none");
  const strip = useRef<HostNode>(null);
  const newest = useRef<HostNode>(null);
  const panes = useRef(new Map<number, HostNode>());
  const cells = useRef(new Map<number, HostNode>());
  const shouldReveal = useRef(false);

  // The column is added by the commit this effect belongs to.
  useLayoutEffect(() => {
    if (shouldReveal.current && newest.current) native.reveal(newest.current);
    shouldReveal.current = false;
  }, [count]);

  const answered = (name: string, found: Promise<boolean>) => {
    void found.then((f) => setAnswer(`${name}:${f}`));
  };
  const add = () => {
    shouldReveal.current = true;
    setCount((n) => n + 1);
  };
  // The new column is named by its ref object, before it exists.
  const addAndFocus = () => {
    setCount((n) => n + 1);
    answered("new", native.focusFirst(newest));
  };
  // The same, the call before the change of state.
  const focusAndAdd = () => {
    answered("new", native.focusFirst(newest));
    setCount((n) => n + 1);
  };
  const numbers = Array.from({ length: count }, (_, n) => n);

  return (
    <Layout>
      <Buttons>
        <Button testID="add" role="button" aria-label="add" onPress={add} />
        <Button testID="add-focus" role="button" aria-label="add and focus" onPress={addAndFocus} />
        <Button testID="focus-add" role="button" aria-label="focus and add" onPress={focusAndAdd} />
        <Button testID="start" role="button" aria-label="start" onPress={() => native.show(strip.current!, "start")} />
        <Button testID="end" role="button" aria-label="end" onPress={() => native.show(strip.current!, "end")} />
        <Button testID="offset" role="button" aria-label="offset" onPress={() => native.show(strip.current!, { offset: 225 })} />
        {[0, 1, 2, 3].map((n) => (
          <Button key={n} testID={`reveal-${n}`} role="button" aria-label={`reveal ${n}`} onPress={() => native.reveal(panes.current.get(n)!)} />
        ))}
        {[0, 3, 4].map((n) => (
          <Button key={`f${n}`} testID={`focus-${n}`} role="button" aria-label={`focus ${n}`}
            onPress={() => answered(String(n), native.focusFirst(panes.current.get(n)!))} />
        ))}
        {[0, 5].map((n) => (
          <Button key={`c${n}`} testID={`cell-reveal-${n}`} role="button" aria-label={`cell ${n}`} onPress={() => native.reveal(cells.current.get(n)!)} />
        ))}
      </Buttons>
      <text testID="focused">{focused}</text>
      <text testID="answer">{answer}</text>
      <Strip testID="strip" ref={strip} horizontal>
        {numbers.map((n) => (
          <Pane key={n} testID={`pane-${n}`} ref={(node: HostNode | null) => {
            if (node) panes.current.set(n, node); else panes.current.delete(n);
            if (n === count - 1) newest.current = node;
          }}>
            <Title>{`Column ${n}`}</Title>
            {hasStop(n) ? <Stop testID={`stop-${n}`} focusable onFocus={() => setFocused(`stop-${n}`)} /> : null}
          </Pane>
        ))}
      </Strip>
      <Tall testID="tall">
        <Spacer />
        <Strip testID="inner" horizontal>
          {CELLS.map((n) => (
            <Pane key={n} testID={`cell-${n}`} ref={(node: HostNode | null) => { if (node) cells.current.set(n, node); else cells.current.delete(n); }} />
          ))}
        </Strip>
        <Spacer />
      </Tall>
    </Layout>
  );
};

render(<App />);
