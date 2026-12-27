// A window that opens at the size it kept (test/kept_size.py, T565; `<Window initialSize>` and
// `onResizeEnd`). Every size the app is told is a line of KEPT_OUT, and the last is the next
// window's, in this process ("Again") or in the next one (KEPT_SIZE).
//
// KEPT_SIZE: the size kept from an earlier start, `740x520`, or nothing.
// KEPT_CONTENT: a size for the window's content as well, `300x200`.
// KEPT_FORGETS: the app is told, and gives nothing back.
import { appendFileSync } from "node:fs";
import { useEffect, useState, type FC } from "react";
import { render, Window, type WindowSize } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const parse = (text: string): WindowSize | undefined => {
  const [width, height] = text.split("x").map(Number);
  return width && height ? { width, height } : undefined;
};

const OUT = process.env.KEPT_OUT ?? "";
const KEPT = parse(process.env.KEPT_SIZE ?? "");
const CONTENT = parse(process.env.KEPT_CONTENT ?? "");
const FORGETS = process.env.KEPT_FORGETS !== undefined;
const LARGER: WindowSize = { width: 700, height: 500 };
const BETWEEN_MS = 400;

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  w-full
  h-full
  bg-surface-1
`;

const Button = tiwi.view`
  w-[40px]
  h-[24px]
`;

//
// Component.
//

const App: FC = () => {
  const [size, setSize] = useState(KEPT);
  const [minSize, setMinSize] = useState<WindowSize | undefined>(undefined);
  const [isOpen, setOpen] = useState(true);

  useEffect(() => {
    if (isOpen) return;
    const timer = setTimeout(() => setOpen(true), BETWEEN_MS);
    return () => clearTimeout(timer);
  }, [isOpen]);

  const keep = (next: WindowSize) => {
    if (OUT) appendFileSync(OUT, JSON.stringify([next.width, next.height]) + "\n");
    if (!FORGETS) setSize(next);
  };

  if (!isOpen) return null;
  return (
    <Window initialContentSize={CONTENT} initialSize={size} minSize={minSize} onClose={() => process.exit(0)} onResizeEnd={keep}>
      <Page testID="ks-page">
        <Button testID="ks-larger" onPress={() => setMinSize(LARGER)} />
        <Button testID="ks-less" onPress={() => setMinSize(undefined)} />
        <Button testID="ks-again" onPress={() => setOpen(false)} />
      </Page>
    </Window>
  );
};

render(<App />);
