// Icons at scale 1, compared (T041): today's drawing beside each way of fitting it to whole
// pixels (src/icon-fit.ts: a whole-pixel stroke, fitted stems, fitted stems only where an icon
// has them, the same with the lines on the icon's center kept there (soft, or 2 px), and fitted
// with 2 px lines), at the sizes the controls use, for a dozen icons and the filled twins. Nothing
// here is the default; the controls draw today's icons.
//
// Two entries a size (a snapshot is at most 1100 points tall, so they do not fit in one):
// - "Icons at 1x": the renderer's own drawing of each way at this display's scale, as a plain
//   strip and with each icon in a box of the control's height with a faint two-pixel cross on its
//   center, so an icon off center shows. test/icons-at-1x-drawn.mjs reads the plain strip to
//   measure how closely the model follows the renderer.
// - "Icons at 1x, enlarged": each icon's pixels at scale 1 from icon-fit's model, magnified (one
//   square a device pixel), so the comparison reads the same on any display.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Row } from "./row.tsx";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";
import { drawing, raster, crisp, pathLayers, type Drawing, type FitMode } from "./icon-fit.ts";
import { COMPARED, STRIP } from "./icon-fit-cases.ts";


//
// Types.
//

type Any = icons.Icon & { f?: string };

//
// Constants.
//

const MODES: { mode: FitMode; name: string }[] = [
  { mode: "today", name: "Today" },
  { mode: "width", name: "Whole-pixel stroke" },
  { mode: "fitted", name: "Fitted stems" },
  { mode: "mixed", name: "Fitted where there are stems; curves as today" },
  { mode: "centerSoft", name: "Centered lines kept, soft" },
  { mode: "center2px", name: "Centered lines kept, 2 px" },
  { mode: "fitted2px", name: "Fitted, 2 px lines" },
];
/** The height of the control an icon of each size sits in (scale.ts: small, regular, large). */
const BOX: Record<number, number> = { 12: 20, 14: 24, 16: 28 };
/** Points a device pixel takes in the magnified pictures. */
const MAG = 5;
/** Coverage levels the magnified pictures show (one layer each). */
const LEVELS = 16;

const ICONS = COMPARED.map((n) => (icons as unknown as Record<string, Any>)[n]);
const STRIP_ICONS = STRIP.map((n) => (icons as unknown as Record<string, Any>)[n]);

//
// Props.
//

interface PixelsProps {
  readonly d: Drawing;
  readonly testID?: string;
}

interface AsDrawnProps {
  readonly d: Drawing;
  readonly label: string;
}

interface BoxedProps {
  readonly d: Drawing;
  readonly box: number;
  readonly label: string;
}

interface CompareProps {
  readonly px: number;
  readonly stroke: number;
}

//
// Style.
//

const Paper = tiwi.view`
  relative
  bg-white
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  w-[960px]
`;

const Layer = tiwi.icon`
  absolute
  left-0
  top-0
  text-black
`;

const Ink = tiwi.icon`
  absolute
  left-0
  top-0
  text-black
  dark:text-primary
`;

const Drawn = tiwi.view`
  relative
  shrink-0
`;

const Frame = tiwi.view`
  absolute
  border
  border-black/35
  dark:border-white/35
`;

const Band = tiwi.view`
  absolute
  bg-black/10
  dark:bg-white/12
`;

const StripName = tiwi.text`
  text-xs
  text-black
  dark:text-primary
  w-[300px]
  shrink-0
`;

const Sheet = tiwi(Column)`
  gap-4
`;

const Mode = tiwi(Column)`
  gap-1.5
`;

const Cases = tiwi(Row)`
  items-start
  gap-2
`;

const Case = tiwi(Column)`
  items-center
  gap-1
`;

const DrawnSheet = tiwi(Column)`
  gap-2
  bg-white
  dark:bg-surface-1
  p-2
  self-start
`;

const DrawnRow = tiwi(Row)`
  items-center
  gap-1.5
`;

const BoxedRow = tiwi(Row)`
  items-center
  gap-2
`;

//
// Component.
//

/** The pixels of a scale-1 drawing, magnified: one layer of squares per coverage level. */
const Pixels: FC<PixelsProps> = props => {
  const { d, testID } = props;
  const cov = raster(d);
  const layers: string[] = Array.from({ length: LEVELS + 1 }, () => "");
  for (let i = 0; i < cov.length; i++) {
    const level = Math.round(cov[i] * LEVELS);
    if (level > 0) layers[level] += `M${i % d.px} ${(i / d.px) | 0}h1v1h-1Z`;
  }
  const side = d.px * MAG;
  return (
    <Paper style={{ w: side, h: side }} testID={testID} role="none">
      {layers.map((p, level) =>
        p ? <Layer key={level} glyph={{ v: d.px, o: p, f: p }} filled style={{ w: side, h: side, opacity: level / LEVELS }} /> : null,
      )}
    </Paper>
  );
};


/** The renderer's drawing of the same geometry, at this display's scale: one layer a stroke width
 *  (the centered candidates draw the lines on the center at another width). */
const AsDrawn: FC<AsDrawnProps> = props => {
  const { d, label } = props;
  return (
    <Drawn style={{ w: d.px, h: d.px }} role="image" aria-label={label}>
      {pathLayers(d).map(({ width, data }) => (
        <Ink
          key={width}
          glyph={{ v: d.px, o: data, f: d.filled ? data : undefined }}
          filled={d.filled}
          stroke={width}
          style={{ w: d.px, h: d.px }}
          role="none"
        />
      ))}
    </Drawn>
  );
};


/** The same drawing in a box of the control's height, with the box's edge and a faint cross two
 *  pixels wide on its center (an even box's center is a pixel edge). */
const Boxed: FC<BoxedProps> = props => {
  const { d, box, label } = props;
  const at = (box - d.px) / 2, mid = box / 2 - 1;
  return (
    <Drawn style={{ w: box, h: box }} role="none">
      <Band style={{ abs: [mid, 0], w: 2, h: box }} />
      <Band style={{ abs: [0, mid], w: box, h: 2 }} />
      <Frame style={{ abs: [0, 0], w: box, h: box }} />
      {pathLayers(d).map(({ width, data }) => (
        <Ink
          key={width}
          glyph={{ v: d.px, o: data, f: d.filled ? data : undefined }}
          filled={d.filled}
          stroke={width}
          style={{ abs: [at, at], w: d.px, h: d.px }}
          role="image"
          aria-label={label}
        />
      ))}
    </Drawn>
  );
};


/** The model's pixels of each way, magnified, with the share of opaque pixels. */
const Enlarged: FC<CompareProps> = props => {
  const { px, stroke } = props;
  const cases = ICONS.flatMap((i) => [{ i, filled: false }, ...(i.f ? [{ i, filled: true }] : [])]);
  return (
    <Sheet>
      <Caption>
        {`${px} px at scale 1, outline stroke ${stroke} units (${Math.round(stroke * px / 24 * 100) / 100} px today). Each picture is the icon's pixels at scale 1, magnified; under it, the share of touched pixels that are fully opaque. Both come from a model of the drawing, black on white in both appearances (they show coverage); the renderer draws stroke ends and round corners a little lighter, so its fitted outlines read 0.1 to 0.2 lower (docs/icons-at-1x.md). Its own pixels: "Icons at 1x: ${px} px".`}
      </Caption>
      {MODES.map(({ mode, name }) => (
        <Mode key={mode}>
          <Text $size="xs" $weight="semibold">{name}</Text>
          <Cases>
            {cases.map(({ i, filled }) => {
              const d = drawing(i, px, stroke, filled, mode);
              return (
                <Case key={i.name + filled} style={{ w: Math.max(px * MAG, 72) }}>
                  {mode === "today" ? <Text $size="xs" $tone="secondary" $truncate>{`${i.name}${filled ? " ·f" : ""}`}</Text> : null}
                  <Pixels d={d} testID={`fit-${mode}-${i.name}${filled ? "-filled" : ""}-${px}`} />
                  <Text $size="xs" $tone="tertiary">{crisp(raster(d)).toFixed(2)}</Text>
                </Case>
              );
            })}
          </Cases>
        </Mode>
      ))}
    </Sheet>
  );
};


/** The renderer's own drawing of each way at this display's scale: a plain strip, then the same
 *  icons each in a box of the control's height. */
const Strips: FC<CompareProps> = props => {
  const { px, stroke } = props;
  const twins = ICONS.filter((i) => i.f);
  return (
    <Sheet>
      <Caption>
        {`${px} px at scale 1, outline stroke ${stroke} units (${Math.round(stroke * px / 24 * 100) / 100} px today), drawn by the renderer at this display's scale: one row a way, in black on white in light and in the theme's own text color on its own surface in dark. On a display at scale 2 these rows are drawn at scale 2; the pictures made at scale 1 are the ones to judge. The magnified pictures are in the entry "Icons at 1x, enlarged: ${px} px".`}
      </Caption>
      <Mode>
        <Text $size="xs" $weight="semibold">As drawn: outlines, then the filled twins</Text>
        <DrawnSheet>
          {MODES.map(({ mode, name }) => (
            <DrawnRow key={mode}>
              <StripName>{name}</StripName>
              {STRIP_ICONS.map((i) => (
                <AsDrawn key={i.name} d={drawing(i, px, stroke, false, mode)} label={`${mode}:${i.name}@${px}`} />
              ))}
              {twins.map((i) => (
                <AsDrawn key={i.name + "-filled"} d={drawing(i, px, stroke, true, mode)} label={`${mode}:${i.name}-filled@${px}`} />
              ))}
            </DrawnRow>
          ))}
        </DrawnSheet>
      </Mode>
      <Mode>
        <Text $size="xs" $weight="semibold">The same outlines, each in a box of the control's height with a faint cross two pixels wide on its center</Text>
        <DrawnSheet>
          {MODES.map(({ mode, name }) => (
            <BoxedRow key={mode}>
              <StripName>{name}</StripName>
              {STRIP_ICONS.map((i) => (
                <Boxed key={i.name} d={drawing(i, px, stroke, false, mode)} box={BOX[px]} label={`boxed ${mode} ${i.name} ${px}`} />
              ))}
            </BoxedRow>
          ))}
        </DrawnSheet>
      </Mode>
    </Sheet>
  );
};


//
// Entries.
//

export const IconsAt1x16 = entry("Icons at 1x: 16 px", () => <Strips px={16} stroke={1.75} />, { group: "Foundations/Icons", size: "content" });
export const IconsAt1x14 = entry("Icons at 1x: 14 px", () => <Strips px={14} stroke={1.75} />, { group: "Foundations/Icons", size: "content" });
export const IconsAt1x12 = entry("Icons at 1x: 12 px", () => <Strips px={12} stroke={1.75} />, { group: "Foundations/Icons", size: "content" });
export const IconsAt1xEnlarged16 = entry("Icons at 1x, enlarged: 16 px", () => <Enlarged px={16} stroke={1.75} />, { group: "Foundations/Icons", size: "content" });
export const IconsAt1xEnlarged14 = entry("Icons at 1x, enlarged: 14 px", () => <Enlarged px={14} stroke={1.75} />, { group: "Foundations/Icons", size: "content" });
export const IconsAt1xEnlarged12 = entry("Icons at 1x, enlarged: 12 px", () => <Enlarged px={12} stroke={1.75} />, { group: "Foundations/Icons", size: "content" });
