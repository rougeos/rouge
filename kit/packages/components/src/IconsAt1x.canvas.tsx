// Icons at scale 1, compared (T041): today's drawing beside each way of fitting it to whole
// pixels (src/icon-fit.ts: a whole-pixel stroke, fitted stems, and fitted stems only where an
// icon has them), at the sizes the controls use, for a dozen icons and the filled twins. Nothing here is the default; the controls draw today's icons.
//
// Each picture is the icon's pixels at scale 1, magnified (one square a device pixel), so the
// comparison reads the same on any display. They come from icon-fit's rasteriser, which follows
// the renderer's to a few percent; test/icons-at-1x-drawn.mjs measures how closely, from the
// "As drawn" row, which is the renderer's own drawing of the same geometry at this display's scale.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Row } from "./row.tsx";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";
import { drawing, raster, crisp, pathData, type Drawing, type FitMode } from "./icon-fit.ts";
import { COMPARED } from "./icon-fit-cases.ts";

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

const Paper = tiwi.view`relative bg-white`;
const Caption = tiwi.text`text-xs text-secondary whitespace-normal w-[960px]`;

type Any = icons.Icon & { f?: string };
const ICONS = COMPARED.map((n) => (icons as unknown as Record<string, Any>)[n]);

/** The pixels of a scale-1 drawing, magnified: one layer of squares per coverage level. */
function Pixels({ d, testID }: { d: Drawing; testID?: string }) {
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
        p ? <icon key={level} glyph={{ v: d.px, o: p, f: p }} filled className="absolute left-0 top-0 text-black" style={{ w: side, h: side, opacity: level / LEVELS }} /> : null,
      )}
    </Paper>
  );
}

/** The renderer's drawing of the same geometry, at this display's scale. */
function AsDrawn({ d, label }: { d: Drawing; label: string }) {
  const p = pathData(d);
  return (
    <icon
      glyph={{ v: d.px, o: p, f: d.filled ? p : undefined }}
      filled={d.filled}
      stroke={d.width}
      style={{ w: d.px, h: d.px, shrink: 0 }}
      className="text-black"
      role="image"
      aria-label={label}
    />
  );
}

function Compare({ px, stroke }: { px: number; stroke: number }) {
  const cases = ICONS.flatMap((i) => [{ i, filled: false }, ...(i.f ? [{ i, filled: true }] : [])]);
  return (
    <Column className="gap-4">
      <Caption>
        {`${px} px at scale 1, outline stroke ${stroke} units (${Math.round(stroke * px / 24 * 100) / 100} px today). Each picture is the icon's pixels at scale 1, magnified; under it, the share of touched pixels that are fully opaque. Both come from a model of the drawing: the renderer draws stroke ends and round corners a little lighter, so on its own pixels a fitted outline with stems reads 0.1 to 0.2 lower (docs/icons-at-1x.md).`}
      </Caption>
      {MODES.map(({ mode, name }) => (
        <Column key={mode} className="gap-1.5">
          <Text $size="xs" $weight="semibold">{name}</Text>
          <Row className="items-start gap-2">
            {cases.map(({ i, filled }) => {
              const d = drawing(i, px, stroke, filled, mode);
              return (
                <Column key={i.name + filled} className="items-center gap-1" style={{ w: Math.max(px * MAG, 72) }}>
                  {mode === "today" ? <Text $size="xs" $tone="secondary" $truncate>{`${i.name}${filled ? " ·f" : ""}`}</Text> : null}
                  <Pixels d={d} testID={`fit-${mode}-${i.name}${filled ? "-filled" : ""}-${px}`} />
                  <Text $size="xs" $tone="tertiary">{crisp(raster(d)).toFixed(2)}</Text>
                </Column>
              );
            })}
          </Row>
        </Column>
      ))}
      <Column className="gap-1.5">
        <Text $size="xs" $weight="semibold">As drawn by the renderer, at this display's scale: one row a way, in the order above</Text>
        <Column className="gap-2 bg-white p-2 self-start">
          {MODES.map(({ mode }) => (
            <Row key={mode} className="items-center gap-1.5">
              {cases.map(({ i, filled }) => (
                <AsDrawn key={i.name + filled} d={drawing(i, px, stroke, filled, mode)} label={`${mode}:${i.name}${filled ? "-filled" : ""}@${px}`} />
              ))}
            </Row>
          ))}
        </Column>
      </Column>
    </Column>
  );
}

export const IconsAt1x16 = entry("Icons at 1x: 16 px", () => <Compare px={16} stroke={1.75} />, { group: "Foundations/Icons", size: "content" });
export const IconsAt1x14 = entry("Icons at 1x: 14 px", () => <Compare px={14} stroke={1.75} />, { group: "Foundations/Icons", size: "content" });
export const IconsAt1x12 = entry("Icons at 1x: 12 px", () => <Compare px={12} stroke={1.75} />, { group: "Foundations/Icons", size: "content" });
