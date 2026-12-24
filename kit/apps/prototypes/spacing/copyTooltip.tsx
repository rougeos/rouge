// A tooltip under its button for the spacing review (T454): a still copy of the library's panel
// (tooltipPanel.tsx), which follows the recipes and is drawn once.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { Column, IconButton, Row, Shortcut } from "@rouge-kit/components";
import { share } from "@rouge-kit/icons";
import { SpaceMark } from "./spaceMark.tsx";

//
// Constants.
//

const FROM_BUTTON = 2;
const SIDE = 8;
const CONTROL = 24;

//
// Style.
//

const Layout = tiwi(Column)`
  relative
  items-start
  gap-0.5
`;

const Panel = tiwi(Row)`
  relative
  items-center
  h-6
  px-2
  gap-2
  rounded-[9px]
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  ring-[0.5px]
  ring-line-1
  dark:ring-line-2
  shadow-xs
`;

const Label = tiwi.text`
  text-xs
  text-primary
`;

const Held = tiwi(Row)`
  relative
`;

//
// Component.
//

export const CopyTooltip: FC = () => (
  <Layout>
    <IconButton icon={share} label={t`Share`} />
    <Panel role="none">
      <Label><Tr>Share</Tr></Label>
      <Held>
        <Shortcut shortcut="Mod+Shift+S" />
        <SpaceMark value={SIDE} left={-SIDE} top={-4} width={SIDE} height={CONTROL} number="below" />
      </Held>
      <SpaceMark value={SIDE} left={0} top={0} width={SIDE} height={CONTROL} number="below" />
      <SpaceMark value={SIDE} right={0} top={0} width={SIDE} height={CONTROL} number="below" />
    </Panel>
    <SpaceMark value={FROM_BUTTON} left={0} top={CONTROL} width={56} height={FROM_BUTTON} number="end" />
  </Layout>
);
