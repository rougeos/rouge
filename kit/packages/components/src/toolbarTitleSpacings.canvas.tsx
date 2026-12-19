// The toolbar's title and subtitle under macOS's lines (T212, D98), for the owner to compare:
// today's pair, whose subtitle margin was tuned for the earlier, taller lines, beside three
// candidates, each centered on the line of the bar's controls.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { chevronLeft, chevronRight, panelLeft, share } from "@rouge-kit/icons";
import { Column } from "./column.tsx";
import { WindowFrame } from "./windowFrame.tsx";
import { IconButton } from "./iconButton.tsx";
import { ToolbarGroup } from "./toolbarGroup.tsx";
import { SearchField } from "./searchField.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle, type ToolbarSubtitleSize, type ToolbarTitleSpacing } from "./toolbar.tsx";

//
// Constants.
//

const CANDIDATES: { id: string; caption: string; spacing: ToolbarTitleSpacing; size: ToolbarSubtitleSize }[] = [
  { id: "today", caption: "Today: 13 over 13 pt on 16 pt lines, the subtitle's margin tuned for the earlier 18 pt lines", spacing: "today", size: "regular" },
  { id: "gap", caption: "A. The gap restored: 13 over 13 pt, 4 pt from the title's baseline to the subtitle's cap height", spacing: "gap", size: "regular" },
  { id: "macos", caption: "B. macOS's pair: 13 over 11 pt, 4 pt apart", spacing: "gap", size: "smaller" },
  { id: "lines", caption: "C. The pair on its own lines: 13 over 13 pt on the 18 pt lines they had before", spacing: "lines", size: "regular" },
];

//
// Style.
//

const Layout = tiwi(Column)`
  gap-4
  p-6
`;

const Note = tiwi.text`
  w-[720px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const SearchSlot = tiwi.view`
  w-[180px]
  shrink
`;

//
// Component.
//

export const ToolbarTitleSpacings: FC = () => (
  <Layout>
    <Note>For the owner to choose (T212). Under macOS's line heights (D98) a window's title and subtitle nearly touch: the subtitle's top margin was tuned on the earlier 18 pt lines, for 4 pt from the title's baseline to the subtitle's cap height, and the shorter lines take 2 pt of it away. macOS 27 draws a 13 pt bold title over an 11 pt subtitle, 4 pt apart, the pair's ink centered on the toolbar's items. Each candidate keeps the pair centered on the line of the bar's controls, and the title alone does not move. Switch between light and dark with the canvas's appearance.</Note>
    {CANDIDATES.map(c => (
      <Column key={c.id} className="gap-2">
        <Caption>{c.caption}</Caption>
        <WindowFrame title="Documents" width={720} height={60} toolbar={
          <Toolbar label="Documents">
            <ToolbarGroup label="Navigation">
              <IconButton icon={panelLeft} label="Sidebar" />
              <IconButton icon={chevronLeft} label="Back" />
              <IconButton icon={chevronRight} label="Forward" isDisabled />
            </ToolbarGroup>
            <ToolbarTitle title="Documents" subtitle="28 Items" subtitleSize={c.size} spacing={c.spacing} testID={`spacing-${c.id}`} />
            <ToolbarSpace />
            <IconButton icon={share} label="Share" />
            <SearchSlot><SearchField variant="light" /></SearchSlot>
          </Toolbar>
        } />
      </Column>
    ))}
  </Layout>
);

export const ToolbarTitleSpacingCompare = entry("Toolbar title: under macOS's lines (compare)", () => <ToolbarTitleSpacings />,
  { group: "Patterns/Toolbar", size: "content", background: "sunken" });
