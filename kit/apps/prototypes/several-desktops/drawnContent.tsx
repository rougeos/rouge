// What a drawn window shows: shapes that tell one window from another as they pass, and nothing to
// use.
import type { FC } from "react";
import { Column, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { Tint, WindowKind } from "./desktops.ts";

//
// Constants.
//

const ROWS = ["Harbor plans", "Field notes", "Maps", "Letters", "Receipts", "Recordings", "Drafts", "Archive", "Shared"];

const LINES = ["Monday, the north beach", "The path along the cliff is closed until the spring.", "Tide tables are in the folder with the permits.", "", "Tuesday, the dunes", "Row three of the fences needs new posts.", "Grass planting starts when the wind drops.", "", "Wednesday, the harbor", "Two boats are booked, the third is not."];

const OUTPUT = ["$ make", "  compiling 1 of 4", "  compiling 2 of 4", "  compiling 3 of 4", "  compiling 4 of 4", "  linking", "done in 12 s", "$"];

const TILES = Array.from({ length: 12 }, (_, i) => i);

//
// Props.
//

interface DrawnContentProps {
  readonly kind: WindowKind;
  readonly tint: Tint;
}

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  overflow-hidden

  ${{
    kind: {
      text: `
        gap-2
        p-5
        bg-window-content
      `,
      list: `
        p-2
        bg-window-content
      `,
      terminal: `
        gap-1
        p-4
        bg-neutral-900
      `,
    },
  }}
`;

const Line = tiwi.text`
  text-sm
  text-primary
`;

const Output = tiwi.text`
  text-xs
  font-mono
  text-white/90
`;

const ListRow = tiwi(Row)`
  shrink-0
  gap-3
  h-10
  px-2
`;

const Mark = tiwi.view`
  size-6
  shrink-0
  rounded-md
  corner-continuous

  ${{
    tint: {
      sky: "bg-sky-400",
      emerald: "bg-emerald-400",
      amber: "bg-amber-400",
      violet: "bg-violet-400",
    },
  }}
`;

const Tiles = tiwi.view`
  flex
  flex-row
  flex-wrap
  content-start
  gap-3
  w-full
  h-full
  p-4
  overflow-hidden
  bg-window-content
`;

const Tile = tiwi(Mark)`
  w-[84px]
  h-[64px]
  rounded-lg
`;

//
// Component.
//

export const DrawnContent: FC<DrawnContentProps> = props => {
  const { kind, tint } = props;

  if (kind === "tiles") {
    return <Tiles>{TILES.map(i => <Tile key={i} role="none" $tint={tint} />)}</Tiles>;
  }
  return (
    <Page $kind={kind}>
      {kind === "text" ? LINES.map((l, i) => <Line key={i}>{l}</Line>) : undefined}
      {kind === "terminal" ? OUTPUT.map((l, i) => <Output key={i}>{l}</Output>) : undefined}
      {kind === "list" ? ROWS.map(r => (
        <ListRow key={r}>
          <Mark role="none" $tint={tint} />
          <Line>{r}</Line>
        </ListRow>
      )) : undefined}
    </Page>
  );
};
