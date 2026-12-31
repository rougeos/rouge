// The focused canvas's toolbar: the entry shown, light or dark, and the zoom; under it, when the task
// names several, a tab for each (pageTabs.tsx). No sidebar, size or background: the focused canvas
// shows the entries as their files set them.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, SegmentedControl, Tooltip } from "@rouge-kit/components";
import { moon, sun } from "@rouge-kit/icons";
import type { Item } from "./entries.ts";
import { PageTabs } from "./pageTabs.tsx";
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

const Layout = tiwi(Column)`
  bg-surface-1
`;

const Bar = tiwi(Row)`
  items-center
  gap-2
  h-11
  ps-4
  pe-3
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

//
// Component.
//

export const FocusToolbar: FC<FocusToolbarProps> = props => {
  const { items, current, isDark, scale, onSelect, onDark, onScale } = props;
  return (
    <Layout>
      <Bar role="toolbar">
        <Heading role="none">
          <Title testID="canvas-title">{current?.title ?? ""}</Title>
          <Subtitle>{current ? `${current.group} · ${current.rel}` : ""}</Subtitle>
        </Heading>
        <Tooltip label="Light or Dark (D)">
          <SegmentedControl testID="appearance" label="Appearance" value={isDark ? "dark" : "light"}
            options={[{ value: "light", label: "Light", icon: sun, isIconOnly: true }, { value: "dark", label: "Dark", icon: moon, isIconOnly: true }]}
            onChange={(v) => onDark(v === "dark")} />
        </Tooltip>
        <ZoomControls scale={scale} onScale={onScale} />
      </Bar>
      {items.length > 1 ? <PageTabs items={items} current={current?.id} onSelect={onSelect} /> : undefined}
    </Layout>
  );
};
