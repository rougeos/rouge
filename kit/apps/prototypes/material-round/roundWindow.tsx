// The standard window of T1604: the library's frame, with the sidebar and the toolbar on the material
// and the panel in it. The sidebar's and the table's rows are copies, in the grays proposed in T862:
// two grays, and in dark a stronger second one on the see-through material.
import type { FC, RefObject } from "react";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { Column, Icon, Row, WindowChromeContext, WindowContent, WindowFrame } from "@rouge-kit/components";
import type { Paint } from "./material-choices.ts";
import { DEVICES, FILES, PLACES } from "./round-places.ts";
import { RoundToolbar } from "./roundToolbar.tsx";

//
// Props.
//

interface RoundWindowProps {
  readonly width: number;
  readonly height: number;
  readonly sidebarWidth: number;
  readonly material: Paint;
  readonly isActive: boolean;
  /** Set to the title bar, the handle it is dragged by. */
  readonly barRef?: RefObject<HostNode | null>;
  readonly testID: string;
}

//
// Style.
//

const Body = tiwi(Row)`
  grow
  min-h-0
`;

const SidePane = tiwi(Column)`
  shrink-0
  overflow-hidden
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
  text-secondary
  dark:text-white/68
`;

const Place = tiwi(Row)`
  h-7
  px-2.5
`;

const Pill = tiwi(Row)`
  items-center
  grow
  px-0.75
  rounded-md
  corner-continuous
  text-primary
  inactive:text-secondary
  dark:inactive:text-white/68

  ${{
    selected: `
      bg-fill-3
      inactive:bg-fill-2
    `,
  }}
`;

const IconCell = tiwi(Row)`
  items-center
  justify-center
  w-[22px]
  shrink-0
`;

const PlaceName = tiwi.text`
  text-xs
  ms-0.75
  truncate
`;

const Columns = tiwi(Row)`
  items-center
  h-7
  shrink-0
  px-[18px]
  border-b
  border-line-1
`;

const ColumnTitle = tiwi.text`
  text-[12px]
  leading-[15px]
  text-secondary

  ${{
    at: {
      name: "grow",
      kind: "w-[100px]",
    },
  }}
`;

const Files = tiwi(Column)`
  px-2.5
  py-2
  overflow-hidden
`;

const File = tiwi(Row)`
  items-center
  h-6
  shrink-0
  px-2
  rounded-md
  corner-continuous

  ${{
    selected: `
      bg-fill-3
      inactive:bg-fill-2
    `,
  }}
`;

const FileIcon = tiwi(IconCell)`
  me-1
  text-secondary
`;

const Cell = tiwi.text`
  text-xs
  text-primary
  truncate

  ${{
    at: {
      name: "grow",
      kind: "w-[100px]",
    },
  }}
`;

//
// Component.
//

export const RoundWindow: FC<RoundWindowProps> = props => {
  const { width, height, sidebarWidth, material, isActive, barRef, testID } = props;

  const place = ({ id, icon, name }: typeof PLACES[number]) => (
    <Place key={id}>
      <Pill $selected={id === "documents"}>
        <IconCell><Icon icon={icon} size={16} /></IconCell>
        <PlaceName>{name}</PlaceName>
      </Pill>
    </Place>
  );

  return (
    <WindowChromeContext.Provider value={{ material, barRef }}>
      <WindowFrame title={t`Documents`} layout="unified" width={width} height={height} isActive={isActive} testID={testID} toolbar={<RoundToolbar title={t`Documents`} subtitle={t`13 items`} />}>
        <Body>
          <SidePane style={{ w: sidebarWidth }}>
            <Header><HeaderText><Tr>Favorites</Tr></HeaderText></Header>
            {PLACES.map(place)}
            <Header><HeaderText><Tr>Devices</Tr></HeaderText></Header>
            {DEVICES.map(place)}
          </SidePane>
          <WindowContent>
            <Columns>
              <ColumnTitle $at="name"><Tr>Name</Tr></ColumnTitle>
              <ColumnTitle $at="kind"><Tr>Kind</Tr></ColumnTitle>
            </Columns>
            <Files>
              {FILES.map(file => (
                <File key={file.id} $selected={file.id === "reading"}>
                  <FileIcon><Icon icon={file.icon} size={16} /></FileIcon>
                  <Cell $at="name">{file.name}</Cell>
                  <Cell $at="kind">{file.kind}</Cell>
                </File>
              ))}
            </Files>
          </WindowContent>
        </Body>
      </WindowFrame>
    </WindowChromeContext.Provider>
  );
};
