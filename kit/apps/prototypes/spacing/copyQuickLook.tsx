// The header of Quick Look for the spacing review (T454): a still copy of the library's
// (quickLookContent.tsx) over the top of its picture. Its buttons are as far from the panel's ends
// as from its top, as a toolbar's are: 8 pt, or 10 as today.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr } from "@rouge-kit/intl";
import { Column, Icon, Row } from "@rouge-kit/components";
import { chevronLeft, chevronRight, externalLink, image, x } from "@rouge-kit/icons";
import { useMeasures } from "./measures.ts";
import { SpaceMark } from "./spaceMark.tsx";

//
// Constants.
//

const STEPS = [
  { key: "previous", icon: chevronLeft },
  { key: "next", icon: chevronRight },
  { key: "open", icon: externalLink },
];

const BUTTON = 24;
const TOGETHER = 4;

//
// Style.
//

const Panel = tiwi(Column)`
  relative
  w-[520px]
  rounded-xl
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  ring-[0.5px]
  ring-line-1
  shadow-floating
`;

const Header = tiwi(Row)`
  items-center
  w-full
`;

const Frame = tiwi(Row)`
  relative
  items-center
  justify-center
  shrink-0
  size-6
  text-primary
`;

const Name = tiwi.text`
  grow
  w-0
  text-sm
  font-semibold
  truncate
`;

const Detail = tiwi.text`
  shrink-0
  text-xs
  text-secondary
`;

const Steps = tiwi(Row)`
  relative
  gap-1
`;

const Stage = tiwi(Row)`
  items-center
  justify-center
  w-full
  h-[72px]
  rounded-b-xl
  corner-continuous
  bg-fill-1
  text-tertiary
`;

//
// Component.
//

export const CopyQuickLook: FC = () => {
  const { quickLookEdge, quickLookGap } = useMeasures();
  return (
    <Panel role="none">
      <Header style={{ h: BUTTON + 2 * quickLookEdge, pl: quickLookEdge, pr: quickLookEdge }}>
        <Frame>
          <Icon icon={x} size={14} />
          <SpaceMark value={quickLookEdge} change="quickLookEdge" left={-quickLookEdge} top={0} width={quickLookEdge} height={BUTTON} number="below" />
          <SpaceMark value={quickLookGap} change="quickLookGap" left={BUTTON} top={0} width={quickLookGap} height={BUTTON} number="below" />
        </Frame>
        <Name style={{ ml: quickLookGap }}><Tr>Lake at dusk.jpg</Tr></Name>
        <Detail style={{ mr: quickLookGap }}><Tr>1,600 × 1,000</Tr></Detail>
        <Steps>
          {STEPS.map(step => <Frame key={step.key}><Icon icon={step.icon} size={14} /></Frame>)}
          <SpaceMark value={quickLookGap} change="quickLookGap" left={-quickLookGap} top={0} width={quickLookGap} height={BUTTON} number="below" />
          <SpaceMark value={TOGETHER} left={BUTTON} top={0} width={TOGETHER} height={BUTTON} number="below" />
          <SpaceMark value={TOGETHER} left={2 * BUTTON + TOGETHER} top={0} width={TOGETHER} height={BUTTON} number="below" />
          <SpaceMark value={quickLookEdge} change="quickLookEdge" right={-quickLookEdge} top={0} width={quickLookEdge} height={BUTTON} number="below" />
        </Steps>
      </Header>
      <Stage><Icon icon={image} size={32} stroke={1} /></Stage>
      <SpaceMark value={quickLookEdge} change="quickLookEdge" left={0} top={0} right={0} height={quickLookEdge} number="end" />
    </Panel>
  );
};
