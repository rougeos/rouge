// The tones of T612's candidates at a glance: for each wallpaper (wallpaper-tint.ts), the opaque
// chrome tone untinted and tinted by the whole picture at each strength, then tinted at the
// strongest by the part under a window in the top start quarter and in the bottom end quarter.
// Light and dark side by side, each drawn in its own colours whatever the canvas's appearance,
// with the contrast of primary text on each as its first line and of secondary text as its second,
// each drawn in its own ink.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, type Text } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";
import { WallpaperField } from "./wallpaperField.tsx";
import { DESKTOP_H, DESKTOP_W } from "./desktop.ts";
import {
  CHROME, STRENGTH, WALLPAPERS, WALLPAPER_IDS, sample, textContrast, tint, type Rect, type WallpaperId,
} from "./wallpaper-tint.ts";

//
// Constants.
//

const SCREEN = [DESKTOP_W, DESKTOP_H] as const;
const THUMB_W = 120, THUMB_H = 76;

// The columns: a name, and the sample and share each takes (no sample: the untinted tone).
const COLUMNS: { name: Text; rect?: Rect; k: number }[] = [
  { name: t`None`, k: 0 },
  { name: t`Subtle`, rect: [0, 0, DESKTOP_W, DESKTOP_H], k: STRENGTH.subtle },
  { name: t`Medium`, rect: [0, 0, DESKTOP_W, DESKTOP_H], k: STRENGTH.medium },
  { name: t`Strong`, rect: [0, 0, DESKTOP_W, DESKTOP_H], k: STRENGTH.strong },
  { name: t`Top start`, rect: [0, 0, DESKTOP_W / 2, DESKTOP_H / 2], k: STRENGTH.strong },
  { name: t`Bottom end`, rect: [DESKTOP_W / 2, DESKTOP_H / 2, DESKTOP_W / 2, DESKTOP_H / 2], k: STRENGTH.strong },
];

// The headings over the columns: what each run of them shows, and how many it spans.
const SPANS: { name: Text; count: number }[] = [
  { name: t`Untinted`, count: 1 },
  { name: t`Whole picture`, count: 3 },
  { name: t`Under a window, strong`, count: 2 },
];
const SWATCH_W = 84, GAP = 6;

const NAMES: Record<WallpaperId, Text> = {
  warm: t`Warm`, cold: t`Cold`, vivid: t`Vivid`, gray: t`Gray`, night: t`Night`, bright: t`Bright`,
};

//
// Style.
//

const Layout = tiwi(Column)`
  gap-3
`;

const Line = tiwi(Row)`
  items-center
  gap-4
`;

const Group = tiwi(Row)`
  gap-1.5
`;

const Heading = tiwi.text`
  text-[11px]
  text-secondary
`;

const SpanHeading = tiwi.text`
  text-[11px]
  font-medium
  text-primary
`;

const GroupHeading = tiwi.text`
  text-xs
  font-semibold
  text-primary
`;

const Thumb = tiwi(Column)`
  gap-1
  w-[120px]
`;

const Picture = tiwi.view`
  relative
  overflow-hidden
  rounded-md
  corner-continuous
`;

const ThumbName = tiwi.text`
  text-xs
  text-secondary
`;

const Swatch = tiwi(Column)`
  justify-center
  gap-0.5
  w-[84px]
  h-[56px]
  px-2
  rounded-md
  corner-continuous
`;

const Primary = tiwi.text`
  text-[13px]
  font-semibold
`;

const Secondary = tiwi.text`
  text-[11px]
  tabular-nums
`;

//
// Component.
//

export const TintTones: FC = () => {
  const headings = (title: Text) => (
    <Column>
      <GroupHeading>{title}</GroupHeading>
      <Group>{SPANS.map((g, i) => <SpanHeading key={i} style={{ w: g.count * SWATCH_W + (g.count - 1) * GAP }}>{g.name}</SpanHeading>)}</Group>
      <Group>{COLUMNS.map((c, i) => <Heading key={i} style={{ w: SWATCH_W }}>{c.name}</Heading>)}</Group>
    </Column>
  );
  const swatches = (id: WallpaperId, isDark: boolean) => (
    <Group>
      {COLUMNS.map((c, i) => {
        const base = isDark ? CHROME.d : CHROME.l;
        const bg = c.rect ? tint(base, sample(WALLPAPERS[id], SCREEN, c.rect), c.k) : base;
        const ink = isDark ? "#ffffff" : "#000000";
        const { primary, secondary } = textContrast(bg, isDark);
        return (
          <Swatch key={i} style={{ fill: bg }}>
            <Primary style={{ color: `${ink}e6` }}>{`${primary.toFixed(1)}:1`}</Primary>
            <Secondary style={{ color: `${ink}94` }}>{`${secondary.toFixed(1)}:1`}</Secondary>
          </Swatch>
        );
      })}
    </Group>
  );
  return (
    <Layout>
      <Line>
        <Thumb />
        {headings(t`Light`)}
        {headings(t`Dark`)}
      </Line>
      {WALLPAPER_IDS.map((id) => (
        <Line key={id}>
          <Thumb>
            <Picture style={{ w: THUMB_W, h: THUMB_H }}>
              <WallpaperField wallpaper={WALLPAPERS[id]} w={THUMB_W} h={THUMB_H} />
            </Picture>
            <ThumbName>{NAMES[id]}</ThumbName>
          </Thumb>
          {swatches(id, false)}
          {swatches(id, true)}
        </Line>
      ))}
    </Layout>
  );
};
