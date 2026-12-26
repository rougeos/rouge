// A window that gives its smallest size (test/window_min_prop.py, T439; `<Window minSize>`). The
// buttons' actions change it: another, none, or a window opened again with it.
//
// MIN_FIRST: the first window's, `360x280`, or nothing for none.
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

const FIRST = parse(process.env.MIN_FIRST ?? "");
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
  const [minSize, setMinSize] = useState(FIRST);
  const [isOpen, setOpen] = useState(true);

  useEffect(() => {
    if (isOpen) return;
    const timer = setTimeout(() => setOpen(true), BETWEEN_MS);
    return () => clearTimeout(timer);
  }, [isOpen]);

  if (!isOpen) return null;
  return (
    <Window minSize={minSize} onClose={() => process.exit(0)}>
      <Page testID="ms-page">
        <Button testID="ms-larger" onPress={() => setMinSize(LARGER)} />
        <Button testID="ms-none" onPress={() => setMinSize(undefined)} />
        <Button testID="ms-again" onPress={() => setOpen(false)} />
      </Page>
    </Window>
  );
};

render(<App />);
