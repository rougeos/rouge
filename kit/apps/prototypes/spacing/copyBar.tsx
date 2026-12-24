// A window's bar with no window controls in it, for the spacing review (T454): the app's own window
// in full screen, or where the platform draws them (windowFrame.tsx, APP_BAR_START). Its first
// control stands from the start edge as its last does from the end, 8 pt, or 12 as today.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { IconButton, Row } from "@rouge-kit/components";
import { panelLeft, share } from "@rouge-kit/icons";
import { useMeasures } from "./measures.ts";
import { SpaceMark } from "./spaceMark.tsx";

//
// Constants.
//

const INSET = 8;
const CONTROL = 28;

//
// Style.
//

const Bar = tiwi(Row)`
  items-center
  justify-between
  w-[620px]
  h-11
  bg-chrome
  ring-[0.5px]
  ring-line-1
`;

const Item = tiwi(Row)`
  relative
`;

//
// Component.
//

export const CopyBar: FC = () => {
  const { barStart } = useMeasures();
  return (
    <Bar role="none" style={{ pl: barStart, pr: INSET }}>
      <Item>
        <IconButton size="large" icon={panelLeft} label={t`Sidebar`} />
        <SpaceMark value={barStart} change="barStart" left={-barStart} top={0} width={barStart} height={CONTROL} number="below" />
      </Item>
      <Item>
        <IconButton size="large" icon={share} label={t`Share`} />
        <SpaceMark value={INSET} right={-INSET} top={0} width={INSET} height={CONTROL} number="below" />
      </Item>
    </Bar>
  );
};
