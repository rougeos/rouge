// The desktop's painter, for its check (test/painter.py; docs/painter.md): a node process with no
// window, started by our compositor as a shell process, that serves the set `kit-check` with
// pieces plain enough to read back from the compositor's picture:
//
// - a bar's middle: blue (#2060c0) with a 1 point red (#e03030) top edge; in the dark, navy
//   (#102040);
// - a button: its own color by button (close #e03030, minimize #e0a020, zoom #30a040), grey
//   (#808080) when pressed;
// - a title: the title in black on white;
// - a shadow: answered with a corner larger than half the piece, which the compositor would take
//   as a protocol error: refused here (`badNumbers`), and the painter goes on;
// - a corner mask: `paint` throws, answered as failed;
// - a cursor: a black square with its hotspot at 3, 3 points.
//
// A title "switch" makes it name the set `kit-check-2`; a title "flood" makes it try to name five
// sets at once, of which the fifth in ten seconds is refused here. Each failure and refusal is
// written to standard error as "painter-check: ...", which the compositor's log shows.
import type { FC } from "react";
import { painter, type PieceRequest } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface ButtonProps {
  readonly request: PieceRequest;
}

//
// Style.
//

const Fill = tiwi.view`
  w-full
  h-full
`;

const BarLight = tiwi.view`
  w-full
  h-full
  bg-[#2060c0]
`;

const Edge = tiwi.view`
  w-full
  h-[1px]
  bg-[#e03030]
`;

const Close = tiwi(Fill)`
  bg-[#e03030]
`;

const Minimize = tiwi(Fill)`
  bg-[#e0a020]
`;

const Zoom = tiwi(Fill)`
  bg-[#30a040]
`;

const Pressed = tiwi(Fill)`
  bg-[#808080]
`;

const BarDark = tiwi.view`
  w-full
  h-full
  bg-[#102040]
`;

const Paper = tiwi.view`
  w-full
  h-full
  bg-white
  justify-center
  px-[4px]
`;

const Words = tiwi.text`
  text-[13px]
  font-semibold
  text-black
`;

const Arrow = tiwi.view`
  w-full
  h-full
  bg-black
`;

//
// Component.
//

const Button: FC<ButtonProps> = props => {
  const { request } = props;
  if (request.look === "pressed") return <Pressed />;
  if (request.button === "minimize") return <Minimize />;
  if (request.button === "zoom") return <Zoom />;
  return <Close />;
};

function switchSets(title: string): void {
  try {
    if (title === "switch") painter.use("kit-check-2");
    if (title === "flood") for (let i = 0; i < 5; i++) painter.use(`kit-check-flood-${i}`);
  } catch (e) {
    process.stderr.write(`painter-check: refused: ${(e as Error).message}\n`);
  }
}

painter.serve("kit-check", request => {
  switch (request.piece) {
    case "barStart":
    case "barMiddle":
    case "barEnd":
      return request.appearance === "dark" ? <BarDark /> : <BarLight><Edge /></BarLight>;
    case "button":
      return <Button request={request} />;
    case "title":
      switchSets(request.title ?? "");
      return <Paper><Words>{request.title}</Words></Paper>;
    case "shadow":
      return { element: <Fill />, corner: request.width, reach: 0 };
    case "cornerMask":
      throw new Error("no corner masks on purpose");
    case "cursor":
      return { element: <Arrow />, hotspot: { x: 3, y: 3 } };
    case "spinner":
      throw new Error("no spinner in this set: the desktop's painter has it");
    case "rim":
      throw new Error("no rim in this set: the desktop's painter has it");
  }
}, {
  onFailed: f => process.stderr.write(`painter-check: not painted: ${f.kind}: ${f.detail}\n`),
});
process.stderr.write("painter-check: serving kit-check\n");
