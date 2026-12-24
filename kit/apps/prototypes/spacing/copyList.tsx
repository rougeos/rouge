// A list for the spacing review (T454): a still copy of the library's rows with an icon and a short
// text at their end (list.tsx), at the regular size, the second selected.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Column, Icon, Row } from "@rouge-kit/components";
import { fileText, image, music } from "@rouge-kit/icons";
import { useMeasures } from "./measures.ts";
import { SpaceMark } from "./spaceMark.tsx";

//
// Constants.
//

const FILES = [
  { key: "report", icon: fileText, name: t`Annual Report`, size: t`2.4 MB` },
  { key: "photos", icon: image, name: t`Harbor at Dusk`, size: t`1.1 GB` },
  { key: "theme", icon: music, name: t`Opening Theme`, size: t`6.1 MB` },
];

const SELECTED = "photos";
const LAST = FILES.length - 1;

const ROW = 24;
const INSET = 10;
const SIDE = 6;
const ICON = 16;

//
// Style.
//

const Card = tiwi(Column)`
  relative
  w-full
  rounded-lg
  corner-continuous
  bg-surface-1
  ring-[0.5px]
  ring-line-1
`;

const Outer = tiwi(Row)`
  h-6
  px-2.5
`;

const Line = tiwi(Row)`
  relative
  items-center
  grow
  h-full
  rounded-md
  corner-continuous
  text-xs
  text-primary

  ${{
    selected: "bg-fill-3",
  }}
`;

const Mark = tiwi(Row)`
  shrink-0
`;

const Name = tiwi.text`
  grow
  w-0
  truncate
`;

const Size = tiwi.text`
  shrink-0
  ms-2
  text-secondary
`;

//
// Component.
//

export const CopyList: FC = () => {
  const { listIcon, listIconGap, listEnds } = useMeasures();
  return (
    <Card role="none" style={{ pt: listEnds, pb: listEnds }}>
      {FILES.map((file, i) => (
        <Outer key={file.key}>
          <Line $selected={file.key === SELECTED} style={{ pl: listIcon, pr: SIDE }}>
            <Mark style={{ mr: listIconGap }}><Icon icon={file.icon} size={ICON} /></Mark>
            <Name>{file.name}</Name>
            <Size>{file.size}</Size>
            {i === LAST ? (
              <>
                <SpaceMark value={INSET} left={-INSET} top={0} width={INSET} height={ROW} number="above" />
                <SpaceMark value={listIcon} change="listIcon" left={0} top={0} width={listIcon} height={ROW} number="below" />
                <SpaceMark value={listIconGap} change="listIconGap" left={listIcon + ICON} top={0} width={listIconGap} height={ROW} number="below" />
                <SpaceMark value={SIDE} right={0} top={0} width={SIDE} height={ROW} number="below" />
                <SpaceMark value={INSET} right={-INSET} top={0} width={INSET} height={ROW} number="above" />
              </>
            ) : undefined}
          </Line>
        </Outer>
      ))}
      <SpaceMark value={listEnds} change="listEnds" left={0} top={0} right={0} height={listEnds} number="end" />
      <SpaceMark value={listEnds} change="listEnds" left={0} bottom={0} right={0} height={listEnds} number="end" />
    </Card>
  );
};
