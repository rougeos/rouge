// The stage's toolbar: what is shown, and the stage settings (appearance, size, background,
// zoom).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { SegmentedControl, Select, Tooltip } from "@rouge-kit/components";
import { moon, sun } from "@rouge-kit/icons";
import type { Item } from "./entries.ts";
import type { BackgroundChoice, Settings, SizeChoice } from "./state.ts";
import { ZoomControls } from "./zoomControls.tsx";

//
// Constants.
//

const SIZES: { value: SizeChoice; label: string }[] = [
  { value: "preferred", label: "Entry's Size" }, { value: "free", label: "Free" }, { value: "content", label: "Content" },
  { value: "popup", label: "Popup" }, { value: "phone", label: "Phone" }, { value: "800x600", label: "800×600" },
  { value: "1280x800", label: "1280×800" }, { value: "1920x1080", label: "1920×1080" },
];
const BACKGROUNDS: { value: BackgroundChoice; label: string }[] = [
  { value: "preferred", label: "Entry's Background" }, { value: "window", label: "Window" }, { value: "sunken", label: "Sunken" },
  { value: "checker", label: "Checker" }, { value: "image", label: "Image" },
];

//
// Props.
//

interface CanvasToolbarProps {
  readonly current: Item | undefined;
  readonly version: number;
  readonly sized: readonly [number, number] | null;
  readonly settings: Settings;
  readonly set: (p: Partial<Settings>) => void;
  readonly onScale: (s: number) => void;
}

//
// Style.
//

const Bar = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
  h-11
  ps-4
  pe-3
  bg-surface-1
`;

const Heading = tiwi.view`
  flex
  flex-col
  grow
  shrink
  min-w-0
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

export const CanvasToolbar: FC<CanvasToolbarProps> = props => {
  const { current, version, sized, settings, set, onScale } = props;
  return (
    <Bar>
      <Heading>
        <Title testID="canvas-title">{current ? current.title : version === 0 ? "" : "No entries"}</Title>
        <Subtitle>{current ? `${current.group} · ${current.rel}${sized ? ` · ${sized[0]}×${sized[1]}` : ""}` : ""}</Subtitle>
      </Heading>
      <Tooltip label="Light or Dark (D)">
        <SegmentedControl testID="appearance" label="Appearance" value={settings.dark ? "dark" : "light"}
          options={[{ value: "light", label: "Light", icon: sun, isIconOnly: true }, { value: "dark", label: "Dark", icon: moon, isIconOnly: true }]}
          onChange={(v) => set({ dark: v === "dark" })} />
      </Tooltip>
      <Select testID="size" label="Stage size" options={SIZES} value={settings.size} onChange={(v) => set({ size: v as SizeChoice })} />
      <Select testID="background" label="Background" options={BACKGROUNDS} value={settings.background} onChange={(v) => set({ background: v as BackgroundChoice })} />
      <ZoomControls scale={settings.scale} onScale={onScale} />
    </Bar>
  );
};

