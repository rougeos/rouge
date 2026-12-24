// A sidebar for the spacing review (T454): a still copy of the library's (sidebar.tsx), on the
// window's tone. Its rows are the ones the list's and the table's follow: the icon 16 pt from the
// edge, the label at 38.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { Column, Icon, Row } from "@rouge-kit/components";
import { clock, download, folder } from "@rouge-kit/icons";
import { useMeasures } from "./measures.ts";
import { SpaceMark } from "./spaceMark.tsx";

//
// Constants.
//

const PLACES = [
  { key: "recents", icon: clock, label: t`Recents`, count: undefined },
  { key: "documents", icon: folder, label: t`Documents`, count: undefined },
  { key: "downloads", icon: download, label: t`Downloads`, count: "3" },
];

const SELECTED = "documents";
const LAST = PLACES.length - 1;

const ROW = 28;
const INSET = 10;
const SIDE = 6;
const ICON = 16;

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  rounded-lg
  corner-continuous
  bg-chrome
`;

const Header = tiwi(Row)`
  items-end
  h-7
  px-4
  pb-1
`;

const HeaderText = tiwi.text`
  text-xs
  font-semibold
  text-tertiary
`;

const Outer = tiwi(Row)`
  h-7
  px-2.5
`;

const Pill = tiwi(Row)`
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

const Label = tiwi.text`
  grow
  min-w-0
  truncate
`;

const Count = tiwi.text`
  shrink-0
  text-tertiary
`;

//
// Component.
//

export const CopySidebar: FC = () => {
  const { sidebarCountEnd } = useMeasures();
  return (
    <Layout role="none">
      <Header><HeaderText><Tr>Favorites</Tr></HeaderText></Header>
      {PLACES.map((place, i) => (
        <Outer key={place.key}>
          <Pill $selected={place.key === SELECTED} style={{ pl: SIDE, pr: sidebarCountEnd }}>
            <Icon icon={place.icon} size={ICON} />
            <Label style={{ ml: SIDE }}>{place.label}</Label>
            {place.count ? <Count>{place.count}</Count> : undefined}
            {i === LAST ? (
              <>
                <SpaceMark value={INSET} left={-INSET} top={0} width={INSET} height={ROW} number="above" />
                <SpaceMark value={SIDE} left={0} top={0} width={SIDE} height={ROW} number="below" />
                <SpaceMark value={SIDE} left={SIDE + ICON} top={0} width={SIDE} height={ROW} number="below" />
                <SpaceMark value={sidebarCountEnd} change="sidebarCountEnd" right={0} top={0} width={sidebarCountEnd} height={ROW} number="below" />
                <SpaceMark value={INSET} right={-INSET} top={0} width={INSET} height={ROW} number="above" />
              </>
            ) : undefined}
          </Pill>
        </Outer>
      ))}
    </Layout>
  );
};
