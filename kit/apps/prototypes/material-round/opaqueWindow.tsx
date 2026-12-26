// A window without a blur, small, in T1604: past the most blurs, or on a card that cannot. Its tone is
// the material's over the wallpaper's one color, so that it looks like the windows beside it.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";
import type { Paint } from "./material-choices.ts";

//
// Props.
//

interface OpaqueWindowProps {
  readonly tone: Paint;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-[148px]
  h-[88px]
  p-1.5
  rounded-window
  corner-continuous
  shadow-window
`;

const Bar = tiwi(Row)`
  items-center
  h-5
  px-1
`;

const Name = tiwi.text`
  text-[11px]
  leading-[14px]
  text-primary
`;

const Panel = tiwi.view`
  grow
  ms-10
  rounded-lg
  corner-continuous
  bg-window-content
`;

//
// Component.
//

export const OpaqueWindow: FC<OpaqueWindowProps> = props => {
  const { tone } = props;

  return (
    <Layout role="none" style={tone}>
      <Bar><Name><Tr>Without blur</Tr></Name></Bar>
      <Panel role="none" />
    </Layout>
  );
};
