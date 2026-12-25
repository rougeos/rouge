// Pointer shapes: one row for each kind a `cursor-*` class names (packages/style/README.md,
// "Pointer shapes"). The pointer over a row's box shows the kind; the line beside it says what the
// running system shows where it has no such shape. No row reacts to hover.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { currentPlatform } from "@rouge-kit/commands";
import { tiwi } from "@rouge-kit/style";
import { Row } from "./row.tsx";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";

//
// Constants.
//

const KINDS = ["default", "none", "context-menu", "help", "pointer", "progress", "wait", "cell", "crosshair", "text", "vertical-text", "alias", "copy", "move", "not-allowed", "grab", "grabbing", "col-resize", "row-resize", "ew-resize", "ns-resize", "nesw-resize", "nwse-resize", "zoom-in", "zoom-out"] as const;

type Kind = (typeof KINDS)[number];

/** What is seen on macOS where it is not the kind's own shape. */
const MAC_LACKS: Partial<Record<Kind, string>> = {
  "context-menu": "the arrow: the renderer has no such shape",
  "vertical-text": "the arrow: the renderer has no such shape",
  help: "the arrow",
  progress: "the arrow",
  wait: "the arrow",
  move: "the open hand",
  cell: "the crosshair",
  "nesw-resize": "the crosshair before macOS 15",
  "nwse-resize": "the crosshair before macOS 15",
  "zoom-in": "the arrow before macOS 15",
  "zoom-out": "the arrow before macOS 15",
};

/** What is seen on Rouge's own desktop where it is not the kind's own shape. */
const DESKTOP_LACKS: Partial<Record<Kind, string>> = {
  "context-menu": "the arrow: the renderer has no such shape",
  "vertical-text": "the arrow: the renderer has no such shape",
  cell: "the arrow: the set has no such cursor",
  move: "the arrow: the set has no such cursor",
  "zoom-in": "the arrow: the set has no such cursor",
  "zoom-out": "the arrow: the set has no such cursor",
  "col-resize": "the left and right arrows of ew-resize",
  "row-resize": "the up and down arrows of ns-resize",
};

//
// Style.
//

const Stage = tiwi(Column)`
  gap-2
  p-6
`;

const Line = tiwi(Row)`
  items-center
  gap-4
`;

const Name = tiwi.view`
  w-32
  shrink-0
`;

const Target = tiwi.view`
  w-48
  h-8
  shrink-0
  rounded-md
  corner-continuous
  bg-fill-2
  ${{
    kind: {
      "default": "cursor-default",
      "none": "cursor-none",
      "context-menu": "cursor-context-menu",
      "help": "cursor-help",
      "pointer": "cursor-pointer",
      "progress": "cursor-progress",
      "wait": "cursor-wait",
      "cell": "cursor-cell",
      "crosshair": "cursor-crosshair",
      "text": "cursor-text",
      "vertical-text": "cursor-vertical-text",
      "alias": "cursor-alias",
      "copy": "cursor-copy",
      "move": "cursor-move",
      "not-allowed": "cursor-not-allowed",
      "grab": "cursor-grab",
      "grabbing": "cursor-grabbing",
      "col-resize": "cursor-col-resize",
      "row-resize": "cursor-row-resize",
      "ew-resize": "cursor-ew-resize",
      "ns-resize": "cursor-ns-resize",
      "nesw-resize": "cursor-nesw-resize",
      "nwse-resize": "cursor-nwse-resize",
      "zoom-in": "cursor-zoom-in",
      "zoom-out": "cursor-zoom-out",
    },
  }}
`;

//
// Component.
//

/** Every kind, with what this system lacks. */
const KindRows: FC = () => {
  const lacks = currentPlatform() === "mac" ? MAC_LACKS : DESKTOP_LACKS;

  return (
    <Stage>
      {KINDS.map(kind => (
        <Line key={kind}>
          <Name>
            <Text>{kind}</Text>
          </Name>
          <Target $kind={kind} testID={`cursor-${kind}`} />
          <Text $tone="secondary">{lacks[kind] ?? ""}</Text>
        </Line>
      ))}
    </Stage>
  );
};

//
// Entries.
//

export const PointerShapes = entry("Pointer shapes", () => <KindRows />, { group: "Foundations/Layout", size: "content" });
