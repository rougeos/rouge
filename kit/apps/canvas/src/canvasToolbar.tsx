// The stage's toolbar: what is shown, and the stage settings (appearance, size, background,
// zoom). The keys are in each control's tooltip.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { IconButton, SegmentedControl, Select, Tooltip, type LineScale } from "@rouge-kit/components";
import { moon, sun, zoomIn, zoomOut } from "@rouge-kit/icons";
import type { Item } from "./entries.ts";
import type { BackgroundChoice, Settings, SizeChoice } from "./state.ts";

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
const SCALES = [0.5, 1, 1.5, 2, 4];
const percent = (s: number) => `${Math.round(s * 100)}%`;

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
  text-tertiary
  truncate
`;

const ZoomControls = tiwi.view`
  flex
  flex-row
  items-center
  gap-1
`;

//
// Component.
//

export const CanvasToolbar: FC<CanvasToolbarProps> = props => {
  const { current, version, sized, settings, set, onScale } = props;
  const scales = SCALES.includes(settings.scale) ? SCALES : [...SCALES, settings.scale].sort((a, b) => a - b);
  const step = (dir: 1 | -1) => {
    const next = dir > 0 ? SCALES.find((v) => v > settings.scale + 1e-6) : [...SCALES].reverse().find((v) => v < settings.scale - 1e-6);
    if (next !== undefined) onScale(next);
  };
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
      <Tooltip label="Line Heights: Ours or macOS's for the Same Size">
        <SegmentedControl testID="lines" label="Line heights" value={settings.lines}
          options={[{ value: "ours", label: "Ours" }, { value: "macos", label: "macOS" }]}
          onChange={(v) => set({ lines: v as LineScale })} />
      </Tooltip>
      <Select testID="size" label="Stage size" options={SIZES} value={settings.size} onChange={(v) => set({ size: v as SizeChoice })} />
      <Select testID="background" label="Background" options={BACKGROUNDS} value={settings.background} onChange={(v) => set({ background: v as BackgroundChoice })} />
      <ZoomControls>
        <Tooltip label="Zoom Out (−)"><IconButton testID="zoom-out" icon={zoomOut} label="Zoom Out" isBare onPress={() => step(-1)} isDisabled={settings.scale <= SCALES[0]} /></Tooltip>
        <Select testID="scale" label="Zoom" options={scales.map((v) => ({ value: String(v), label: percent(v) }))} value={String(settings.scale)} onChange={(v) => onScale(Number(v))} width={76} />
        <Tooltip label="Zoom In (+)"><IconButton testID="zoom-in" icon={zoomIn} label="Zoom In" isBare onPress={() => step(1)} isDisabled={settings.scale >= SCALES[SCALES.length - 1]} /></Tooltip>
      </ZoomControls>
    </Bar>
  );
};

