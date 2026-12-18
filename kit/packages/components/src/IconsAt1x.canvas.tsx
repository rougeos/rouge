// Icons at scale 1, compared (T041): today's drawing beside each way of fitting it to whole
// pixels (src/icon-fit.ts: a whole-pixel stroke, fitted stems, and fitted stems only where an
// icon has them), at the sizes the controls use, for a dozen icons and the filled twins. Nothing here is the default; the controls draw today's icons.
//
// Each picture is the icon's pixels at scale 1, magnified (one square a device pixel), so the
// comparison reads the same on any display. They come from icon-fit's rasteriser, which follows
// the renderer's to a few percent; test/icons-at-1x-drawn.mjs measures how closely, from the
// "As drawn" row, which is the renderer's own drawing of the same geometry at this display's scale.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Row } from "./row.tsx";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";
import { drawing, raster, crisp, pathData, type Drawing, type FitMode } from "./icon-fit.ts";
import { COMPARED } from "./icon-fit-cases.ts";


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
];
/** Points a device pixel takes in the magnified pictures. */
const MAG = 5;
/** Coverage levels the magnified pictures show (one layer each). */
const LEVELS = 16;

const ICONS = COMPARED.map((n) => (icons as unknown as Record<string, Any>)[n]);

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
  text-black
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
  p-2
  self-start
`;

const DrawnRow = tiwi(Row)`
  items-center
  gap-1.5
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


/** The renderer's drawing of the same geometry, at this display's scale. */
const AsDrawn: FC<AsDrawnProps> = props => {
  const { d, label } = props;
  const p = pathData(d);
  return (
    <Ink
      glyph={{ v: d.px, o: p, f: d.filled ? p : undefined }}
      filled={d.filled}
      stroke={d.width}
      style={{ w: d.px, h: d.px, shrink: 0 }}
      role="image"
      aria-label={label}
    />
  );
};


const Compare: FC<CompareProps> = props => {
  const { px, stroke } = props;
  const cases = ICONS.flatMap((i) => [{ i, filled: false }, ...(i.f ? [{ i, filled: true }] : [])]);
  return (
    <Sheet>
      <Caption>
        {`${px} px at scale 1, outline stroke ${stroke} units (${Math.round(stroke * px / 24 * 100) / 100} px today). Each picture is the icon's pixels at scale 1, magnified; under it, the share of touched pixels that are fully opaque. Both come from a model of the drawing: the renderer draws stroke ends and round corners a little lighter, so on its own pixels a fitted outline with stems reads 0.1 to 0.2 lower (docs/icons-at-1x.md).`}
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
      <Mode>
        <Text $size="xs" $weight="semibold">As drawn by the renderer, at this display's scale: one row a way, in the order above</Text>
        <DrawnSheet>
          {MODES.map(({ mode }) => (
            <DrawnRow key={mode}>
              {cases.map(({ i, filled }) => (
                <AsDrawn key={i.name + filled} d={drawing(i, px, stroke, filled, mode)} label={`${mode}:${i.name}${filled ? "-filled" : ""}@${px}`} />
              ))}
            </DrawnRow>
          ))}
        </DrawnSheet>
      </Mode>
    </Sheet>
  );
};


//
// Entries.
//

export const IconsAt1x16 = entry("Icons at 1x: 16 px", () => <Compare px={16} stroke={1.75} />, { group: "Foundations/Icons", size: "content" });
export const IconsAt1x14 = entry("Icons at 1x: 14 px", () => <Compare px={14} stroke={1.75} />, { group: "Foundations/Icons", size: "content" });
export const IconsAt1x12 = entry("Icons at 1x: 12 px", () => <Compare px={12} stroke={1.75} />, { group: "Foundations/Icons", size: "content" });
