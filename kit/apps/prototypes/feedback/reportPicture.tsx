// The picture that goes with a report (T1902): the screen as it was before the report was opened.
// A drag across it covers that part with a filled box (never a blur, which can be read back), with
// no tool to choose first; a press on a box takes it away. Cut keeps the part dragged over next.
//
// The picture is one the canvas drew of the desktop prototype beforehand (screen-*.png, from the
// entry "Desktop: report feedback, the picture's source"), standing in for what the compositor
// will take.
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { useState, type FC } from "react";
import { Button, Column, IconButton, Row, SegmentedControl } from "@rouge-kit/components";
import { crop, image as imageIcon, trash, undo } from "@rouge-kit/icons";
import { Tr, plural, t } from "@rouge-kit/intl";
import { Image, type TrackEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { NEW_PICTURE, type Area, type Picture } from "./useReport.ts";

//
// Types.
//

interface Drag {
  readonly from: readonly [number, number];
  readonly to: readonly [number, number];
}

//
// Constants.
//

const SCREEN = { w: 1440, h: 900 };
const FULL: Area = { x: 0, y: 0, w: 1, h: 1 };
/** The window in front in the picture (Messages, under the 28 pt bar). */
const FRONT: Area = { x: 600 / 1440, y: 240 / 900, w: 780 / 1440, h: 520 / 900 };

// Found from the folder the canvas runs in, as the canvas's own test pictures are: a bundle does
// not keep this file's place.
const HERE = (() => {
  for (let d = process.cwd(); ; d = dirname(d)) {
    const at = [join(d, "apps/prototypes/feedback"), join(d, "kit/apps/prototypes/feedback")].find(existsSync);
    if (at || dirname(d) === d) {
      return at ?? d;
    }
  }
})();
const LIGHT = { path: join(HERE, "screen-light.png") };
const DARK = { path: join(HERE, "screen-dark.png") };

/** A press that moved less than this, in points, is a press and not a drag. */
const SLOP = 4;

const areaOf = (d: Drag): Area => ({ x: Math.min(d.from[0], d.to[0]), y: Math.min(d.from[1], d.to[1]), w: Math.abs(d.to[0] - d.from[0]), h: Math.abs(d.to[1] - d.from[1]) });
const clamp = (v: number) => Math.min(1, Math.max(0, v));

//
// Props.
//

interface ReportPictureProps {
  readonly picture: Picture;
  /** The most the picture may take, in points. */
  readonly width: number;
  readonly height: number;
  readonly testID: string;
  readonly onChange: (picture: Picture) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-2
  items-center
`;

// The room for the picture, so that the report keeps its size whatever is cut.
const Room = tiwi(Column)`
  items-center
  justify-center
`;

const Frame = tiwi.view`
  relative
  overflow-hidden
  rounded-lg
  corner-continuous
  bg-surface-2
`;

// The line round the picture, over it, so that a dark picture still ends on a dark panel.
const Edge = tiwi.view`
  absolute
  inset-0
  rounded-lg
  corner-continuous
  border-hairline
  border-line-2
`;

const Light = tiwi(Image)`
  absolute
  dark:hidden
`;

const Dark = tiwi(Image)`
  absolute
  hidden
  dark:flex
`;

// The box as it is sent is black. The line round it is only here: without it a box on a dark
// picture cannot be seen.
const Cover = tiwi.view`
  absolute
  bg-black
  border
  border-white/50
`;

const Rubber = tiwi.view`
  absolute
  border
  border-accent

  ${{
    covering: "bg-black/70",
  }}
`;

const Catcher = tiwi.view`
  absolute
  inset-0
`;

const Tools = tiwi(Row)`
  items-center
  gap-1.5
  w-full
`;

const Grow = tiwi.view`
  grow
`;

const Hint = tiwi.text`
  w-full
  text-xs
  text-tertiary
  truncate
`;

const Absent = tiwi(Column)`
  items-center
  justify-center
  gap-2
  rounded-lg
  corner-continuous
  border
  border-dashed
  border-line-2
`;

const AbsentText = tiwi.text`
  text-sm
  text-tertiary
`;

//
// Component.
//

export const ReportPicture: FC<ReportPictureProps> = props => {
  const { picture, width, height, testID, onChange } = props;
  const [isCutting, setIsCutting] = useState(false);
  const [drag, setDrag] = useState<Drag | undefined>(undefined);
  const { isIncluded, scope, cut, covers } = picture;

  if (!isIncluded) {
    return (
      <Layout role="none">
        <Absent role="none" style={{ w: width, h: height }}>
          <AbsentText><Tr>No picture will be sent.</Tr></AbsentText>
          <Button icon={imageIcon} testID={`${testID}-add`} onPress={() => onChange(NEW_PICTURE)}>{t`Add Picture`}</Button>
        </Absent>
      </Layout>
    );
  }

  // The part of the screen that is shown, and how many points a whole screen takes at that size.
  const part = cut ?? (scope === "window" ? FRONT : FULL);
  const scale = Math.min(width / (part.w * SCREEN.w), height / (part.h * SCREEN.h));
  const whole = { w: SCREEN.w * scale, h: SCREEN.h * scale };
  const shown = { w: part.w * whole.w, h: part.h * whole.h };
  const place = (a: Area) => ({ abs: [(a.x - part.x) * whole.w, (a.y - part.y) * whole.h] as [number, number], w: a.w * whole.w, h: a.h * whole.h });
  const picturePlace = place(FULL);

  const onTrack = (e: TrackEvent) => {
    // In shares of the screen.
    const at: [number, number] = [part.x + clamp(e.x / e.w) * part.w, part.y + clamp(e.y / e.h) * part.h];
    if (e.phase === "down") {
      setDrag({ from: at, to: at });
      return;
    }
    if (!drag) {
      return;
    }
    if (e.phase === "move") {
      setDrag({ from: drag.from, to: at });
      return;
    }
    setDrag(undefined);
    if (e.canceled) {
      return;
    }
    const area = areaOf({ from: drag.from, to: at });
    if (area.w * whole.w < SLOP && area.h * whole.h < SLOP) {
      const hit = covers.findLastIndex(c => at[0] >= c.x && at[0] <= c.x + c.w && at[1] >= c.y && at[1] <= c.y + c.h);
      if (hit >= 0 && !isCutting) {
        onChange({ ...picture, covers: covers.filter((_, i) => i !== hit) });
      }
    } else if (isCutting) {
      setIsCutting(false);
      onChange({ ...picture, cut: area });
    } else {
      onChange({ ...picture, covers: [...covers, area] });
    }
  };

  const count = covers.length;

  return (
    <Layout role="none">
      <Room role="none" style={{ w: width, h: height }}>
        <Frame role="none" style={{ w: shown.w, h: shown.h }} testID={testID}>
          <Light source={LIGHT} fit="fill" style={picturePlace} isDecorative />
          <Dark source={DARK} fit="fill" style={picturePlace} isDecorative />
          {covers.map((c, i) => <Cover key={i} role="none" style={place(c)} testID={`${testID}-cover-${i}`} />)}
          {drag ? <Rubber role="none" style={place(areaOf(drag))} $covering={!isCutting} /> : null}
          <Edge role="none" />
          <Catcher role="image" aria-label={t`Picture of your screen, ${plural(count, { one: "# part covered", other: "# parts covered" })}`} testID={`${testID}-catcher`} onTrack={onTrack} />
        </Frame>
      </Room>
      <Tools role="group" aria-label={t`Picture`}>
        <SegmentedControl
          size="small"
          label={t`Show`}
          options={[{ value: "screen", label: t`Screen` }, { value: "window", label: t`Window` }]}
          value={scope}
          testID={`${testID}-scope`}
          onChange={to => onChange({ ...picture, scope: to as Picture["scope"], cut: undefined })}
        />
        <Grow role="none" />
        {cut || count > 0 ? (
          <IconButton size="small" icon={undo} label={t`Undo`} testID={`${testID}-undo`} onPress={() => onChange(cut ? { ...picture, cut: undefined } : { ...picture, covers: covers.slice(0, -1) })} />
        ) : null}
        <Button size="small" variant="light" icon={crop} isOpen={isCutting} testID={`${testID}-cut`} onPress={() => setIsCutting(!isCutting)}>{t`Cut`}</Button>
        <IconButton size="small" icon={trash} label={t`Leave the Picture Out`} testID={`${testID}-remove`} onPress={() => onChange({ ...picture, isIncluded: false })} />
      </Tools>
      <Hint>{isCutting ? t`Drag over the part to keep.` : t`Drag over anything private to cover it.`}</Hint>
    </Layout>
  );
};
