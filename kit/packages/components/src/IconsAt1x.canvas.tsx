// Icons at scale 1, compared (T041): today's drawing beside each way of fitting it to whole
// pixels (src/icon-fit.ts), at the sizes the controls use, for a dozen icons and the filled
// twins. Nothing here is the default; the controls draw today's icons.
//
// Each picture is the icon's pixels at scale 1, magnified (one square a device pixel), so the
// comparison reads the same on any display. They come from icon-fit's rasteriser, which follows
// the renderer's to a few percent; test/icons-at-1x-drawn.mjs measures how closely, from the
// "As drawn" row, which is the renderer's own drawing of the same geometry at this display's scale.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import * as icons from "@rouge-kit/icons";
import { Row, Column, Text } from "./layout.tsx";
import { drawing, raster, crisp, pathData, type Drawing, type FitMode } from "./icon-fit.ts";
import { COMPARED } from "./icon-fit-cases.ts";

const MODES: { mode: FitMode; name: string }[] = [
  { mode: "today", name: "Today" },
  { mode: "width", name: "Whole-pixel stroke" },
  { mode: "fitted", name: "Fitted stems" },
];
/** Points a device pixel takes in the magnified pictures. */
const MAG = 5;
/** Coverage levels the magnified pictures show (one layer each). */
const LEVELS = 16;

const Paper = tiwi.view`relative bg-white`;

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
    <Column $gap="4">
      <Text $size="xs" $tone="secondary">
        {`${px} px at scale 1, outline stroke ${stroke} units (${Math.round(stroke * px / 24 * 100) / 100} px today). Under each picture: the share of touched pixels that are fully opaque.`}
      </Text>
      {MODES.map(({ mode, name }) => (
        <Column key={mode} $gap="1.5">
          <Text $size="xs" $weight="semibold">{name}</Text>
          <Row $gap="2" $align="start">
            {cases.map(({ i, filled }) => {
              const d = drawing(i, px, stroke, filled, mode);
              return (
                <Column key={i.name + filled} $gap="1" $align="center" style={{ w: Math.max(px * MAG, 72) }}>
                  {mode === "today" ? <Text $size="xs" $tone="secondary" $truncate>{`${i.name}${filled ? " ·f" : ""}`}</Text> : null}
                  <Pixels d={d} testID={`fit-${mode}-${i.name}${filled ? "-filled" : ""}-${px}`} />
                  <Text $size="xs" $tone="tertiary">{crisp(raster(d)).toFixed(2)}</Text>
                </Column>
              );
            })}
          </Row>
        </Column>
      ))}
      <Column $gap="1.5">
        <Text $size="xs" $weight="semibold">As drawn, at this display's scale: today, whole-pixel stroke, fitted</Text>
        <Row $gap="2" className="bg-white p-2 self-start">
          {MODES.map(({ mode }) => (
            <Row key={mode} $gap="1.5">
              {cases.map(({ i, filled }) => (
                <AsDrawn key={i.name + filled} d={drawing(i, px, stroke, filled, mode)} label={`${mode}:${i.name}${filled ? "-filled" : ""}@${px}`} />
              ))}
            </Row>
          ))}
        </Row>
      </Column>
    </Column>
  );
}

export const IconsAt1x16 = entry("Icons at 1x: 16 px", () => <Compare px={16} stroke={1.75} />, { group: "Components/Foundations", size: "content" });
export const IconsAt1x14 = entry("Icons at 1x: 14 px", () => <Compare px={14} stroke={1.75} />, { group: "Components/Foundations", size: "content" });
export const IconsAt1x12 = entry("Icons at 1x: 12 px", () => <Compare px={12} stroke={1.75} />, { group: "Components/Foundations", size: "content" });
