// A popover under its button for the spacing review (T454): a still copy of the library's panel
// (popover.tsx). The panel stands from its button as a menu and a tooltip do, or 2 pt further as
// today.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Button, Checkbox, Column } from "@rouge-kit/components";
import { useMeasures } from "./measures.ts";
import { SpaceMark } from "./spaceMark.tsx";

//
// Constants.
//

const EDGE = 12;
const BETWEEN = 8;
const CONTROL = 24;

//
// Style.
//

const Layout = tiwi(Column)`
  relative
  items-start
`;

const Panel = tiwi(Column)`
  relative
  w-[220px]
  p-3
  gap-2
  rounded-xl
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  text-primary
  ring-[0.5px]
  ring-line-1
  dark:ring-line-2
  shadow-menu
`;

//
// Component.
//

export const CopyPopover: FC = () => {
  const { popoverGap } = useMeasures();
  return (
    <Layout style={{ gap: popoverGap }}>
      <Button>Columns</Button>
      <Panel role="none">
        <Checkbox isInitiallyChecked>Kind</Checkbox>
        <Checkbox isInitiallyChecked>Size</Checkbox>
        <SpaceMark value={EDGE} left={0} top={0} width={EDGE} bottom={0} number="below" />
        <SpaceMark value={EDGE} right={0} top={0} width={EDGE} bottom={0} number="below" />
        <SpaceMark value={EDGE} left={0} top={0} right={0} height={EDGE} number="end" />
        <SpaceMark value={BETWEEN} left={EDGE} top={EDGE + CONTROL} right={EDGE} height={BETWEEN} number="end" />
        <SpaceMark value={EDGE} left={0} bottom={0} right={0} height={EDGE} number="end" />
      </Panel>
      <SpaceMark value={popoverGap} change="popoverGap" left={0} top={CONTROL} width={72} height={popoverGap} number="start" />
    </Layout>
  );
};
