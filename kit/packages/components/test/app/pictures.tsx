// Off-screen pictures (test/pictures.py; docs/pictures.md): trees rendered with renderPicture,
// with no window of theirs, and what came back written to the folder PICTURES_OUT: one raw file a
// picture (NAME.bgra, premultiplied B, G, R, A) and results.json, written last, with each
// picture's size or failure. The window itself only says that it ran.
//
// - panic: the first picture panics on purpose (KIT_PICTURE_PANIC_AT=1), and the next is whole;
// - block: 40 by 20 points of blue (#2060c0) with a 1 point red (#e03030) border, at scale 1 and 2;
// - text: "Pictures" in black on white, 80 by 20 points, at scale 1 and 2;
// - the window frame's pieces, to learn which of them the CPU painter draws: the window's shadow
//   around a rounded box, a 13 point title at scale 2, a rounded bar with a 1 pixel border, a
//   button's disc;
// - too large: 5000 by 10 points at scale 2;
// - from an effect: the block again, asked from the window's own useEffect, while React is
//   committing (the canvas's entries ask their pictures that way);
// - busy: one slow picture (a shadow of 4000 by 4000 pixels, about 100 ms), then at once, while it
//   renders, 70 small ones: 64 may wait, the rest are refused (`busy`).
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { useEffect, type FC, type ReactElement } from "react";
import { PictureError, render, renderPicture, type PictureSpec } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const OUT = process.env.PICTURES_OUT ?? "";

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  p-[10px]
  bg-white
`;

const Note = tiwi.text`
  text-[12px]
`;

const Block = tiwi.view`
  w-full
  h-full
  bg-[#2060c0]
  border
  border-[#e03030]
`;

const Paper = tiwi.view`
  w-full
  h-full
  bg-white
  justify-center
`;

const Words = tiwi.text`
  text-[13px]
  text-black
`;

const Ground = tiwi.view`
  w-full
  h-full
  items-center
  justify-center
`;

const Raised = tiwi.view`
  w-[120px]
  h-[60px]
  rounded-[12px]
  bg-white
  shadow-window
`;

const Title = tiwi.text`
  text-[13px]
  font-semibold
  text-black
`;

const Bar = tiwi.view`
  w-full
  h-full
  rounded-[6px]
  bg-[#f0f0f0]
  border
  border-[#c0c0c0]
`;

const Disc = tiwi.view`
  w-[12px]
  h-[12px]
  rounded-full
  bg-[#ff5f57]
`;

//
// Component.
//

interface Case {
  readonly name: string;
  readonly tree: ReactElement;
  readonly spec: PictureSpec;
}

const CASES: readonly Case[] = [
  // The first picture panics (KIT_PICTURE_PANIC_AT=1, set by the check): the next must be whole.
  { name: "panic", tree: <Block />, spec: { width: 40, height: 20, scale: 1 } },
  { name: "block-1", tree: <Block />, spec: { width: 40, height: 20, scale: 1 } },
  { name: "block-2", tree: <Block />, spec: { width: 40, height: 20, scale: 2 } },
  { name: "text-1", tree: <Paper><Words>Pictures</Words></Paper>, spec: { width: 80, height: 20, scale: 1 } },
  { name: "text-2", tree: <Paper><Words>Pictures</Words></Paper>, spec: { width: 80, height: 20, scale: 2 } },
  { name: "shadow", tree: <Ground><Raised /></Ground>, spec: { width: 200, height: 140, scale: 2 } },
  { name: "title", tree: <Ground><Title>Documents</Title></Ground>, spec: { width: 300, height: 28, scale: 2 } },
  { name: "bar", tree: <Bar />, spec: { width: 200, height: 28, scale: 2 } },
  { name: "disc", tree: <Ground><Disc /></Ground>, spec: { width: 14, height: 14, scale: 2 } },
  { name: "too-large", tree: <Block />, spec: { width: 5000, height: 10, scale: 2 } },
];

type Result = { readonly width: number; readonly height: number; readonly ms: number } | { readonly kind: string; readonly detail: string };

async function one(c: Case): Promise<Result> {
  const t0 = performance.now();
  try {
    const p = await renderPicture(c.tree, c.spec);
    writeFileSync(join(OUT, `${c.name}.bgra`), p.pixels);
    return { width: p.width, height: p.height, ms: performance.now() - t0 };
  } catch (e) {
    if (e instanceof PictureError) return { kind: e.kind, detail: e.detail };
    return { kind: "thrown", detail: String(e) };
  }
}

/** The picture the window's effect asked for (App, below). */
let fromEffect: Promise<Result> | undefined;

async function run() {
  mkdirSync(OUT, { recursive: true });
  const results: Record<string, Result> = {};
  for (const c of CASES) results[c.name] = await one(c);
  for (let i = 0; i < 500 && !fromEffect; i++) await new Promise(r => setTimeout(r, 10));
  results["from-an-effect"] = fromEffect ? await fromEffect : { kind: "thrown", detail: "the window's effect never ran" };
  // The pictures thread busy with a slow one, then 70 asked at once: 64 wait, the rest are refused.
  const t0 = performance.now();
  const slow = renderPicture(<Ground><Raised /></Ground>, { width: 2000, height: 2000, scale: 2 }).then(() => performance.now() - t0, e => String(e));
  const many = Array.from({ length: 70 }, () => renderPicture(<Block />, { width: 10, height: 10, scale: 1 }).then(() => "ok", e => (e instanceof PictureError ? e.kind : "thrown")));
  const askedMs = performance.now() - t0;
  const kinds = await Promise.all(many);
  writeFileSync(join(OUT, "results.json"), JSON.stringify({ results, many: kinds, slowMs: await slow, askedMs }));
}

const App: FC = () => {
  useEffect(() => {
    fromEffect = one({ name: "from-an-effect", tree: <Block />, spec: { width: 40, height: 20, scale: 1 } });
  }, []);

  return (
    <Page>
      <Note>Pictures rendered off screen; see results.json.</Note>
    </Page>
  );
};

render(<App />);
void run();
