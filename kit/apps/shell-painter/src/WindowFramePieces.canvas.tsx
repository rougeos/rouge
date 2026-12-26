// The pieces the desktop's painter gives the compositor for the frames it draws (T258,
// docs/painter.md), each rendered off screen as the painter renders it, at 1x and 2x, in light and
// dark, for an active and an inactive window, beside the frame assembled from those same pictures
// the way the compositor puts them together: the shadow cut in nine and stretched around the
// window, the bar's start and end with its middle stretched between them, the controls and the
// title over the bar, the four corners cut by the corner mask, and the light line on the window's
// edge cut in nine as the shadow is, over all of it. The frame is assembled at the
// design's geometry (a 38-point bar, the lights 12 points wide with the first one's center 19 in
// from the corner, the corner radius 18); the compositor still asks for its older sizes (a
// 28-point bar, 14-point buttons, radius 10) until its constants change. Two more rows: a long
// title that must be cut, and a title in a right-to-left script. Last, the spinner's sheet (D202)
// at 1x and 2x, as the compositor asks for it: 11 cells of 32 points a row, 116 phases.
import { deflateSync } from "node:zlib";
import { useEffect, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Image, renderPicture, type Picture, type PieceAnswer, type PieceRequest } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { paint } from "./paint.tsx";

//
// Constants.
//

/** The assembled window, in points, and the design's geometry. */
const WINDOW = { width: 340, height: 150 };
const BAR = 38;
const CAP = 12;
const MIDDLE = 32;
const RADIUS = 18;
const CONTROL = 20;
const CONTROL_START = 9;
const TITLE_INSET = 81;

/** The shadow's size as the compositor asks it, in points: the largest reach, and for the active
 *  window how much of the window is inside each corner and the room for its blur's end. */
const SHADOW = { reach: 59, inside: 60, fade: 8 };

/** The entries' place in the canvas: beside the desktop's other pieces. */
const OPTIONS = { group: "Desktop/Window frame", size: "content" as const };

/** The spinner's sheet as the compositor asks for it: 11 cells of 32 points a row. */
const SPINNER = { cell: 32, columns: 11, phases: 116 };

const TITLES = {
  normal: "Documents",
  long: "Quarterly planning notes for the design review, with every attachment from the last meeting",
  rightToLeft: "التقرير السنوي للمشروع.pdf",
};

type Appearance = "light" | "dark";

interface Shown {
  readonly label: string;
  readonly png: Uint8Array;
  readonly width: number;
  readonly height: number;
}

interface Painted {
  readonly pieces: readonly Shown[];
  readonly frame: Shown;
}

/** A picture as a PNG: its pixels are BGRA, premultiplied. */
function png(picture: Picture): Uint8Array {
  const { width, height, pixels } = picture;
  const raw = new Uint8Array((width * 4 + 1) * height);
  for (let y = 0; y < height; y++) {
    const row = y * (width * 4 + 1);
    for (let x = 0; x < width; x++) {
      const i = (y * width + x) * 4;
      const o = row + 1 + x * 4;
      const a = pixels[i + 3]!;
      const un = (c: number) => (a === 0 ? 0 : Math.min(255, Math.round((c * 255) / a)));
      raw[o] = un(pixels[i + 2]!);
      raw[o + 1] = un(pixels[i + 1]!);
      raw[o + 2] = un(pixels[i]!);
      raw[o + 3] = a;
    }
  }
  const crcTable = Array.from({ length: 256 }, (_, n) => {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    return c >>> 0;
  });
  const chunk = (kind: string, body: Uint8Array) => {
    const out = new Uint8Array(12 + body.length);
    const view = new DataView(out.buffer);
    view.setUint32(0, body.length);
    for (let i = 0; i < 4; i++) out[4 + i] = kind.charCodeAt(i);
    out.set(body, 8);
    let crc = 0xffffffff;
    for (let i = 4; i < 8 + body.length; i++) crc = crcTable[(crc ^ out[i]!) & 0xff]! ^ (crc >>> 8);
    view.setUint32(8 + body.length, (crc ^ 0xffffffff) >>> 0);
    return out;
  };
  const header = new Uint8Array(13);
  new DataView(header.buffer).setUint32(0, width);
  new DataView(header.buffer).setUint32(4, height);
  header.set([8, 6, 0, 0, 0], 8);
  const parts = [new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", header), chunk("IDAT", deflateSync(raw)), chunk("IEND", new Uint8Array())];
  const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
  parts.reduce((at, p) => (out.set(p, at), at + p.length), 0);
  return out;
}

/** A blank picture of `width` by `height` pixels, to assemble into. */
function blank(width: number, height: number): Picture {
  return { width, height, pixels: new Uint8Array(width * height * 4) };
}

/** `src`'s pixel (sx, sy) over `dst`'s (dx, dy), premultiplied. */
function over(dst: Picture, dx: number, dy: number, src: Picture, sx: number, sy: number) {
  if (dx < 0 || dy < 0 || dx >= dst.width || dy >= dst.height) return;
  const s = (sy * src.width + sx) * 4;
  const d = (dy * dst.width + dx) * 4;
  const keep = 255 - src.pixels[s + 3]!;
  for (let k = 0; k < 4; k++) dst.pixels[d + k] = src.pixels[s + k]! + Math.round((dst.pixels[d + k]! * keep) / 255);
}

/** `src` drawn into the `w` by `h` box at (x, y) of `dst`, stretched by nearest pixels. */
function place(dst: Picture, src: Picture, x: number, y: number, w = src.width, h = src.height) {
  for (let j = 0; j < h; j++) {
    for (let i = 0; i < w; i++) over(dst, x + i, y + j, src, Math.min(src.width - 1, Math.floor((i * src.width) / w)), Math.min(src.height - 1, Math.floor((j * src.height) / h)));
  }
}

/** The compositor's nine-slice: `src`'s corners of `a` pixels kept, its middle row and column
 *  stretched, into the `w` by `h` box at (x, y). */
function nineSlice(dst: Picture, src: Picture, a: number, x: number, y: number, w: number, h: number) {
  const col = (i: number) => (i < a ? i : i >= w - a ? src.width - (w - i) : a);
  const row = (j: number) => (j < a ? j : j >= h - a ? src.height - (h - j) : a);
  for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) over(dst, x + i, y + j, src, col(i), row(j));
}

/** The window's four corners cut by the top-left corner's mask (its alpha), turned for each. */
function cut(window: Picture, mask: Picture) {
  const r = mask.width;
  for (let j = 0; j < r; j++) {
    for (let i = 0; i < r; i++) {
      const alpha = mask.pixels[(j * r + i) * 4 + 3]!;
      for (const [x, y] of [[i, j], [window.width - 1 - i, j], [i, window.height - 1 - j], [window.width - 1 - i, window.height - 1 - j]] as const) {
        const d = (y * window.width + x) * 4;
        for (let k = 0; k < 4; k++) window.pixels[d + k] = Math.round((window.pixels[d + k]! * alpha) / 255);
      }
    }
  }
}

/** Every piece of a frame, painted as the painter paints it, and the frame they assemble into. */
async function paintFrame(appearance: Appearance, scale: number, isActive: boolean, title: string): Promise<Painted> {
  const px = (pt: number) => Math.round(pt * scale);
  const shown: Shown[] = [];
  const ask = async (label: string, request: Omit<PieceRequest, "pixelWidth" | "pixelHeight" | "scale" | "appearance">) => {
    const full: PieceRequest = { ...request, pixelWidth: Math.ceil(request.width * scale), pixelHeight: Math.ceil(request.height * scale), scale, appearance };
    const painted = paint(full);
    const answer: PieceAnswer = "element" in painted ? painted : { element: painted };
    const picture = await renderPicture(answer.element, { width: full.width, height: full.height, scale, appearance });
    shown.push({ label, png: png(picture), width: picture.width, height: picture.height });
    return { picture, answer };
  };
  const look = isActive ? "normal" : "inactive";
  const start = await ask("Bar start", { piece: "barStart", width: CAP, height: BAR, isActive });
  const middle = await ask("Bar middle", { piece: "barMiddle", width: MIDDLE, height: BAR, isActive });
  const end = await ask("Bar end", { piece: "barEnd", width: CAP, height: BAR, isActive });
  const buttons = [];
  for (const button of ["close", "minimize", "zoom"] as const) {
    buttons.push(await ask(`${button[0]!.toUpperCase()}${button.slice(1)}`, { piece: "button", width: CONTROL, height: CONTROL, button, look }));
  }
  if (isActive) {
    await ask("Close, hover", { piece: "button", width: CONTROL, height: CONTROL, button: "close", look: "hover" });
    await ask("Close, pressed", { piece: "button", width: CONTROL, height: CONTROL, button: "close", look: "pressed" });
  }
  const titleWidth = WINDOW.width - 2 * TITLE_INSET;
  const titlePiece = await ask("Title", { piece: "title", width: titleWidth, height: BAR, isActive, title });
  const mask = await ask("Corner mask", { piece: "cornerMask", width: RADIUS, height: RADIUS, radius: RADIUS });
  // The shadow at the size the compositor asks it at (`shadow_key`, desktop/compositor/src/frames.rs):
  // twice the largest reach and the corner's whole curve, plus one. A continuous corner runs 1.25
  // times its radius, here with the line one point outside the window. The active window's holds
  // more of the window, and room for its wide blur to end (T832).
  const curve = Math.ceil(1.25 * (RADIUS + 1) - 1);
  const inside = isActive ? SHADOW.inside + SHADOW.fade : curve;
  const side = (2 * px(SHADOW.reach + inside) + 1) / scale;
  const shadow = await ask("Shadow", { piece: "shadow", width: side, height: side, isActive, radius: RADIUS });
  // The rim at the size the compositor asks it at (`rim_key`, frames.rs): the corner's curve twice,
  // plus one.
  const rimSide = (2 * px(curve) + 1) / scale;
  const rim = await ask("Rim", { piece: "rim", width: rimSide, height: rimSide, radius: RADIUS });

  const w = px(WINDOW.width);
  const h = px(WINDOW.height);
  const content = await renderPicture(<Content />, { width: WINDOW.width, height: WINDOW.height, scale, appearance });
  const window = blank(w, h);
  place(window, content, 0, 0);
  place(window, start.picture, 0, 0);
  place(window, middle.picture, px(CAP), 0, w - 2 * px(CAP), px(BAR));
  place(window, end.picture, w - px(CAP), 0);
  buttons.forEach((b, i) => place(window, b.picture, px(CONTROL_START + i * CONTROL), px(CONTROL_START)));
  place(window, titlePiece.picture, px(TITLE_INSET), 0);
  cut(window, mask.picture);
  nineSlice(window, rim.picture, px(curve), 0, 0, w, h);
  const b = px(shadow.answer.reach ?? 0);
  const a = px(shadow.answer.corner ?? 0);
  const frame = blank(w + 2 * b, h + 2 * b);
  nineSlice(frame, shadow.picture, a, 0, 0, frame.width, frame.height);
  place(frame, window, b, b);
  return { pieces: shown, frame: { label: "Assembled", png: png(frame), width: frame.width, height: frame.height } };
}

/** The spinner's sheet, painted as the painter paints it. */
async function paintSpinner(scale: number): Promise<Shown> {
  const side = SPINNER.cell * SPINNER.columns;
  const request: PieceRequest = { piece: "spinner", width: side, height: side, pixelWidth: Math.round(side * scale), pixelHeight: Math.round(side * scale), scale, appearance: "light", phases: SPINNER.phases, columns: SPINNER.columns };
  const painted = paint(request);
  const element = "element" in painted ? painted.element : painted;
  const picture = await renderPicture(element, { width: side, height: side, scale, appearance: "light" });
  return { label: `Spinner sheet, ${SPINNER.phases} phases`, png: png(picture), width: picture.width, height: picture.height };
}

//
// Props.
//

interface ShownPictureProps {
  readonly shown: Shown;
  readonly scale: number;
}

interface FrameRowProps {
  readonly label: string;
  readonly appearance: Appearance;
  readonly scale: number;
  readonly isActive: boolean;
  readonly title: string;
  /** Show the title and the assembled frame only (the rows for titles). */
  readonly hasOnlyTitle?: boolean;
}

interface SpinnerPageProps {
  readonly scale: number;
}

interface PiecesPageProps {
  readonly appearance: Appearance;
  readonly scale: number;
}

//
// Style.
//

const Content = tiwi.view`
  w-full
  h-full
  bg-surface-1
`;

const Page = tiwi.view`
  gap-6
  p-4
`;

const Row = tiwi.view`
  gap-2
`;

const Heading = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

// A desk behind the pictures, in the appearance they were painted for, so that the shadow and the
// clear parts of each piece read as they would on a desktop.
const Desk = tiwi.view`
  flex-row
  flex-wrap
  items-start
  gap-4
  p-4
  rounded-lg

  ${{
    appearance: {
      light: "bg-[#c9ced6]",
      dark: "bg-[#24262b]",
    },
  }}
`;

const Labeled = tiwi.view`
  items-start
  gap-1
`;

const Caption = tiwi.text`
  text-xs

  ${{
    appearance: {
      light: "text-black/60",
      dark: "text-white/60",
    },
  }}
`;

const Said = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

const ShownPicture: FC<ShownPictureProps> = props => {
  const { shown, scale } = props;

  return (
    <Image source={{ bytes: shown.png }} fit="fill" label={shown.label} style={{ w: shown.width / scale, h: shown.height / scale }} />
  );
};

const FrameRow: FC<FrameRowProps> = props => {
  const { label, appearance, scale, isActive, title, hasOnlyTitle } = props;
  const [painted, setPainted] = useState<Painted | string>("Painting…");

  useEffect(() => {
    let isLive = true;
    paintFrame(appearance, scale, isActive, title).then(
      p => isLive && setPainted(p),
      e => isLive && setPainted(`Could not paint: ${String((e as Error)?.message ?? e)}`),
    );
    return () => {
      isLive = false;
    };
  }, [appearance, scale, isActive, title]);

  if (typeof painted === "string") {
    return (
      <Row>
        <Heading>{label}</Heading>
        <Said>{painted}</Said>
      </Row>
    );
  }
  const pieces = hasOnlyTitle ? painted.pieces.filter(p => p.label === "Title") : painted.pieces;
  return (
    <Row>
      <Heading>{label}</Heading>
      <Desk $appearance={appearance}>
        {pieces.map(p => (
          <Labeled key={p.label}>
            <ShownPicture shown={p} scale={scale} />
            <Caption $appearance={appearance}>{p.label}</Caption>
          </Labeled>
        ))}
      </Desk>
      <Desk $appearance={appearance}>
        <Labeled>
          <ShownPicture shown={painted.frame} scale={scale} />
          <Caption $appearance={appearance}>{painted.frame.label}</Caption>
        </Labeled>
      </Desk>
    </Row>
  );
};

const SpinnerPage: FC<SpinnerPageProps> = props => {
  const { scale } = props;
  const [painted, setPainted] = useState<Shown | string>("Painting…");

  useEffect(() => {
    let isLive = true;
    paintSpinner(scale).then(
      p => isLive && setPainted(p),
      e => isLive && setPainted(`Could not paint: ${String((e as Error)?.message ?? e)}`),
    );
    return () => {
      isLive = false;
    };
  }, [scale]);

  return (
    <Page>
      <Row>
        <Heading>Spinner (a window whose app is not answering)</Heading>
        {typeof painted === "string" ? (
          <Said>{painted}</Said>
        ) : (
          <Desk $appearance="light">
            <Labeled>
              <ShownPicture shown={painted} scale={scale} />
              <Caption $appearance="light">{painted.label}</Caption>
            </Labeled>
          </Desk>
        )}
      </Row>
    </Page>
  );
};

const PiecesPage: FC<PiecesPageProps> = props => {
  const { appearance, scale } = props;

  return (
    <Page>
      <FrameRow label="Active" appearance={appearance} scale={scale} isActive title={TITLES.normal} />
      <FrameRow label="Inactive" appearance={appearance} scale={scale} isActive={false} title={TITLES.normal} />
      <FrameRow label="A long title, cut" appearance={appearance} scale={scale} isActive title={TITLES.long} hasOnlyTitle />
      <FrameRow label="A right-to-left title" appearance={appearance} scale={scale} isActive title={TITLES.rightToLeft} hasOnlyTitle />
    </Page>
  );
};

export const Light1x = entry("Pieces, light, 1x", () => <PiecesPage appearance="light" scale={1} />, OPTIONS);
export const Light2x = entry("Pieces, light, 2x", () => <PiecesPage appearance="light" scale={2} />, OPTIONS);
export const Dark1x = entry("Pieces, dark, 1x", () => <PiecesPage appearance="dark" scale={1} />, OPTIONS);
export const Dark2x = entry("Pieces, dark, 2x", () => <PiecesPage appearance="dark" scale={2} />, OPTIONS);
export const Spinner1x = entry("Spinner sheet, 1x", () => <SpinnerPage scale={1} />, OPTIONS);
export const Spinner2x = entry("Spinner sheet, 2x", () => <SpinnerPage scale={2} />, OPTIONS);
