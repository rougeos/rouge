// The toolbar title's subtitle at three sizes, for the owner to compare (T166): today's 13 pt
// and two smaller ones, each with the gap tuned for it, in an active and an inactive window.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { chevronLeft, chevronRight, panelLeft, share } from "@rouge-kit/icons";
import { Column } from "./column.tsx";
import { WindowFrame } from "./windowFrame.tsx";
import { IconButton } from "./iconButton.tsx";
import { ToolbarGroup } from "./toolbarGroup.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { SearchField } from "./searchField.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle, type ToolbarSubtitleSize } from "./toolbar.tsx";

//
// Constants.
//

const SIZES: { value: ToolbarSubtitleSize; label: string }[] = [
  { value: "regular", label: "13 pt (Today)" },
  { value: "small", label: "12 pt" },
  { value: "smaller", label: "11 pt" },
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

export const ToolbarSubtitleSizes: FC = () => {
  const [size, setSize] = useState<ToolbarSubtitleSize>("regular");

  return (
    <Layout>
      <Note>For the owner to choose (T166). The subtitle under a toolbar title at today's 13 pt, at 12 pt (the small controls' text) and at 11 pt, each on its own line box (18, 16 and 16 pt) and each 4 pt from the title's baseline to its own cap height, the gap that is now the default for every size (it was 8). macOS 27 draws its pair as a 13 pt bold title over an 11 pt subtitle, 4 pt apart, the title alone at 15 pt. Ours, to judge: 12 pt, one step under the title on our own scale, with Inter at 11 pt in tertiary ink close to the edge of easy reading. The pair stays centred on the controls' line; the title alone does not move. Switch between light and dark with the canvas's appearance.</Note>
      <SegmentedControl label="Subtitle Size" options={SIZES} value={size} testID="subtitle-size" onChange={setSize} />
      {[true, false].map(isActive => (
        <Column key={String(isActive)} className="gap-2">
          <Caption>{isActive ? "Active" : "Inactive"}</Caption>
          <WindowFrame title="Documents" isActive={isActive} width={720} height={120} toolbar={
            <Toolbar label="Documents">
              <ToolbarGroup label="Navigation">
                <IconButton icon={panelLeft} label="Sidebar" />
                <IconButton icon={chevronLeft} label="Back" />
                <IconButton icon={chevronRight} label="Forward" isDisabled />
              </ToolbarGroup>
              <ToolbarTitle title="Documents" subtitle="28 Items" subtitleSize={size} testID={`subtitle-${isActive ? "active" : "inactive"}`} />
              <ToolbarSpace />
              <IconButton icon={share} label="Share" />
              <SearchSlot><SearchField variant="light" /></SearchSlot>
            </Toolbar>
          } />
        </Column>
      ))}
    </Layout>
  );
};

export const ToolbarSubtitleSizeCompare = entry("Toolbar title: subtitle size (compare)", () => <ToolbarSubtitleSizes />,
  { group: "Patterns/Toolbar", size: "content", background: "sunken" });
