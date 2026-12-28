// The minimize round in one view (T1941): how the path bends, how fast it goes, how large the Files window
// is, and the desktop they change. One window stands on the left, one in the middle and one on the right. The yellow light sends a window to the dock; its picture there brings it back,
// also while it is still on its way.
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, type Text } from "@rouge-kit/intl";
import { Button, Column, Row, SegmentedControl } from "@rouge-kit/components";
import { APPS } from "../dock/dock-apps.ts";
import { useDockDesktop, type DockWindow } from "../dock/useDockDesktop.ts";
import { MinimizeDesktop } from "./minimizeDesktop.tsx";
import { BENDS, SPEEDS, type Bend, type Speed } from "./way.ts";

//
// Types.
//

type FilesSize = "small" | "large" | "full";

//
// Constants.
//

/** Between two windows, when all are sent. */
const ONE_BY_ONE_MS = 120;

const SIZES: { value: FilesSize; label: Text }[] = [{ value: "small", label: t`Small` }, { value: "large", label: t`Large` }, { value: "full", label: t`Full` }];
const FILES_SIZES: Record<Exclude<FilesSize, "full">, readonly [number, number]> = { small: [820, 480], large: [1100, 660] };

const WINDOWS: readonly DockWindow[] = [
  { id: "videos-1", app: "videos", title: t`Across the Bay`, at: [928, 72], size: [480, 344], isMinimized: false, isZoomed: false },
  { id: "messages-1", app: "messages", title: APPS.messages.windowTitle, at: [400, 230], size: [640, 480], isMinimized: false, isZoomed: false },
  { id: "files-1", app: "files", title: APPS.files.windowTitle, at: [24, 40], size: FILES_SIZES.small, isMinimized: false, isZoomed: false },
];

//
// Props.
//

interface MinimizeTryProps {
  /** Pictures only. */
  readonly initialBend?: Bend;
  readonly initialSize?: FilesSize;
}

interface QuestionProps<V extends string> {
  readonly label: Text;
  readonly options: { value: V; label: Text }[];
  readonly value: V;
  readonly testID: string;
  readonly onChange: (value: V) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-4
`;

const Switches = tiwi(Row)`
  items-end
  gap-4
`;

const Cell = tiwi(Column)`
  items-start
  gap-1
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

function Question<V extends string>(props: QuestionProps<V>) {
  const { label, options, value, testID, onChange } = props;
  return (
    <Cell>
      <Label>{label}</Label>
      <SegmentedControl label={label} options={options} value={value} size="small" testID={testID} onChange={onChange} />
    </Cell>
  );
}

export const MinimizeTry: FC<MinimizeTryProps> = props => {
  const { initialBend = "side", initialSize = "small" } = props;
  const [bend, setBend] = useState<Bend>(initialBend);
  const [speed, setSpeed] = useState<Speed>("normal");
  const [size, setSize] = useState<FilesSize>(initialSize);
  const own = useDockDesktop({ windows: WINDOWS });
  const timers = useRef<ReturnType<typeof setTimeout>[]>([]);
  useEffect(() => () => timers.current.forEach(clearTimeout), []);

  // The switch sets the size of Files, over what the desktop's own state says.
  const windows = own.desktop.windows.map(w => (w.id === "files-1" ? { ...w, size: FILES_SIZES[size === "full" ? "large" : size], isZoomed: size === "full" } : w));
  const state = {
    ...own,
    desktop: { ...own.desktop, windows },
    onZoom: (id: string) => {
      if (id === "files-1") {
        setSize(size === "full" ? "large" : "full");
      }
    },
  };

  const isAnyOpen = windows.some(w => !w.isMinimized);
  const sendAll = () => {
    timers.current.forEach(clearTimeout);
    // Away from the front window back, and back in the order that leaves the front one in front.
    const sent = isAnyOpen ? windows.filter(w => !w.isMinimized).reverse() : [...windows];
    timers.current = sent.map((w, i) => setTimeout(() => (isAnyOpen ? own.onMinimize(w.id) : own.onRestore(w.id)), i * ONE_BY_ONE_MS));
  };

  return (
    <Layout>
      <Switches>
        <Question label={t`The curve`} options={BENDS} value={bend} testID="minimize-bend" onChange={setBend} />
        <Question label={t`Speed`} options={SPEEDS} value={speed} testID="minimize-speed" onChange={setSpeed} />
        <Question label={t`The Files window`} options={SIZES} value={size} testID="minimize-size" onChange={setSize} />
        <Button size="small" testID="minimize-all" onPress={sendAll}>{isAnyOpen ? t`Minimize All` : t`Bring All Back`}</Button>
      </Switches>
      <MinimizeDesktop bend={bend} speed={speed} state={state} />
    </Layout>
  );
};
