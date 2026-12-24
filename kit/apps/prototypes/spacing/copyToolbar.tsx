// A window's toolbar for the spacing review (T454): the library's frame and controls (toolbar.tsx,
// windowFrame.tsx) in a row of this file, whose items stand apart as the toolbar stands from its
// window, 8 pt, or 10 as today.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { IconButton, Row, SearchField, Toolbar, ToolbarGroup, ToolbarSpace, ToolbarTitle, WindowContent, WindowFrame } from "@rouge-kit/components";
import { chevronLeft, chevronRight, folderPlus, layoutGrid, layoutList, panelLeft, share } from "@rouge-kit/icons";
import { CopySegments } from "./copySegments.tsx";
import { useMeasures } from "./measures.ts";
import { SpaceMark } from "./spaceMark.tsx";

//
// Constants.
//

const VIEWS = [
  { key: "icons", label: t`Icons`, icon: layoutGrid },
  { key: "list", label: t`List`, icon: layoutList },
];

const INSET = 8;
const TOGETHER = 4;
const CONTROL = 28;

//
// Style.
//

const Items = tiwi(Row)`
  items-center
  grow
  h-full
`;

const Item = tiwi(Row)`
  relative
  shrink-0
`;

const SearchBox = tiwi(Row)`
  relative
  w-[150px]
  shrink-0
`;

//
// Component.
//

export const CopyToolbar: FC = () => {
  const { toolbarGap } = useMeasures();
  const before = <SpaceMark value={toolbarGap} change="toolbarGap" left={-toolbarGap} top={0} width={toolbarGap} height={CONTROL} number="below" />;
  return (
    <WindowFrame title={t`Documents`} layout="unified" width={620} height={96} toolbar={
      <Toolbar label={t`Documents`}>
        <Items style={{ gap: toolbarGap }}>
          <Item>
            <ToolbarGroup label={t`Navigation`}>
              <IconButton icon={panelLeft} label={t`Sidebar`} />
              <IconButton icon={chevronLeft} label={t`Back`} />
              <IconButton icon={chevronRight} label={t`Forward`} />
            </ToolbarGroup>
            <SpaceMark value={TOGETHER} left={CONTROL} top={0} width={TOGETHER} height={CONTROL} number="below" />
            <SpaceMark value={TOGETHER} left={2 * CONTROL + TOGETHER} top={0} width={TOGETHER} height={CONTROL} number="below" />
            <SpaceMark value={toolbarGap} change="toolbarGap" right={-toolbarGap} top={0} width={toolbarGap} height={CONTROL} number="below" />
          </Item>
          <ToolbarTitle title={t`Documents`} subtitle={t`8 Items`} />
          <ToolbarSpace />
          <Item><CopySegments segments={VIEWS} size="large" isOnMaterial /></Item>
          <Item>
            <ToolbarGroup label={t`Actions`}>
              <IconButton icon={folderPlus} label={t`New Folder`} />
              <IconButton icon={share} label={t`Share`} />
            </ToolbarGroup>
            {before}
            <SpaceMark value={TOGETHER} left={CONTROL} top={0} width={TOGETHER} height={CONTROL} number="below" />
          </Item>
          <SearchBox>
            <SearchField variant="light" />
            {before}
            <SpaceMark value={INSET} right={-INSET} top={0} width={INSET} height={CONTROL} number="below" />
            <SpaceMark value={INSET} left={0} top={-INSET} right={0} height={INSET} number="start" />
          </SearchBox>
        </Items>
      </Toolbar>
    }>
      <WindowContent isAlone />
    </WindowFrame>
  );
};
