// The focused canvas's toolbar: the entry shown (and, when the task names several, a switch
// between them; a menu for more than three, whose titles do not fit side by side), light or dark,
// and the zoom. No sidebar, size or background: the focused canvas
// shows the entries as their files set them.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, SegmentedControl, Select, Tooltip } from "@rouge-kit/components";
import { moon, sun } from "@rouge-kit/icons";
import type { Item } from "./entries.ts";
import { ZoomControls } from "./zoomControls.tsx";

//
// Props.
//

interface FocusToolbarProps {
  /** The task's entries found on this branch, in the task's order. */
  readonly items: readonly Item[];
  readonly current: Item | undefined;
  readonly isDark: boolean;
  readonly scale: number;
  readonly onSelect: (id: string) => void;
  readonly onDark: (isDark: boolean) => void;
  readonly onScale: (s: number) => void;
}

//
// Style.
//

const Bar = tiwi(Row)`
  items-center
  gap-2
  h-11
  ps-4
  pe-3
  bg-surface-1
`;

const Heading = tiwi(Column)`
  grow
  shrink
`;

const Title = tiwi.text`
  font-medium
  text-primary
  truncate
`;

const Subtitle = tiwi.text`
  text-xs
  text-secondary
  truncate
`;

const Switcher = tiwi(Row)`
  grow
  shrink
`;

//
// Component.
//

/** The most entries shown side by side. */
const TABS_MAX = 3;

export const FocusToolbar: FC<FocusToolbarProps> = props => {
  const { items, current, isDark, scale, onSelect, onDark, onScale } = props;
  const options = items.map((it) => ({ value: it.id, label: it.title }));
  return (
    <Bar role="toolbar">
      {items.length > TABS_MAX ? (
        <Switcher role="none">
          <Select testID="focus-entries" label="Entry" value={current?.id ?? ""} size="small" options={options} onChange={onSelect} />
        </Switcher>
      ) : items.length > 1 ? (
        <Switcher role="none">
          <SegmentedControl testID="focus-entries" label="Entry" value={current?.id ?? ""} size="small" options={options} onChange={onSelect} />
        </Switcher>
      ) : (
        <Heading role="none">
          <Title testID="canvas-title">{current?.title ?? ""}</Title>
          <Subtitle>{current ? `${current.group} · ${current.rel}` : ""}</Subtitle>
        </Heading>
      )}
      <Tooltip label="Light or Dark (D)">
        <SegmentedControl testID="appearance" label="Appearance" value={isDark ? "dark" : "light"}
          options={[{ value: "light", label: "Light", icon: sun, isIconOnly: true }, { value: "dark", label: "Dark", icon: moon, isIconOnly: true }]}
          onChange={(v) => onDark(v === "dark")} />
      </Tooltip>
      <ZoomControls scale={scale} onScale={onScale} />
    </Bar>
  );
};
