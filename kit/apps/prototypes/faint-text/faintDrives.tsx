// Two rows of settings for the faint text comparison (T862): a value in the secondary ink beside a
// button that can be used and one that cannot, so that the two can be told apart. The button is a
// copy of the library's (button.tsx), with the disabled fade of the look given.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";
import type { FaintLook } from "./faint-look.ts";

//
// Constants.
//

const DRIVES = [
  { key: "photos", name: t`Photo Drive`, state: t`412 GB available`, isConnected: true },
  { key: "backup", name: t`Backup Drive`, state: t`Not connected`, isConnected: false },
];

//
// Props.
//

interface FaintDrivesProps {
  readonly look: FaintLook;
}

//
// Style.
//

// The window's content, that the panel stands on.
const Content = tiwi(Column)`
  w-full
  p-4
  rounded-xl
  corner-continuous
  bg-window-content
`;

const Panel = tiwi(Column)`
  w-full
  px-3
  rounded-lg
  corner-continuous
  bg-fill-1
`;

const Drive = tiwi(Row)`
  items-center
  gap-3
  h-10

  ${{
    rule: `
      border-t
      border-line-0
    `,
  }}
`;

const Name = tiwi.text`
  grow
  text-xs
  text-primary
`;

const State = tiwi.text`
  text-xs
  text-secondary
`;

const Button = tiwi(Row)`
  items-center
  h-6
  px-2
  rounded-lg
  corner-continuous
  bg-fill-2
  text-primary

  ${{
    fade: {
      today: "opacity-disabled",
      proposed: "opacity-40",
    },
  }}
`;

const ButtonLabel = tiwi.text`
  text-xs
`;

//
// Component.
//

export const FaintDrives: FC<FaintDrivesProps> = props => {
  const { look } = props;
  return (
    <Content>
      <Panel>
        {DRIVES.map((drive, i) => (
          <Drive key={drive.key} $rule={i > 0}>
            <Name>{drive.name}</Name>
            <State>{drive.state}</State>
            <Button role="button" $fade={drive.isConnected ? undefined : look}><ButtonLabel>{t`Eject`}</ButtonLabel></Button>
          </Drive>
        ))}
      </Panel>
    </Content>
  );
};
