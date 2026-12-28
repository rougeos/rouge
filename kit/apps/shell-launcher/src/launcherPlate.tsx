// The plate that the launcher and the list of shortcuts share: a large field over what it finds, as
// large with any content, so that it never changes under the eye.
import type { FC, ReactNode } from "react";
import { Column } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface LauncherPlateProps {
  readonly label: Text;
  readonly field: ReactNode;
  readonly children: ReactNode;
  readonly testID: string;
}

//
// Style.
//

// The room for the plate's shadow, the same on opposite sides: the middle of the surface is the
// middle of the plate.
const Layout = tiwi(Column)`
  px-[72px]
  py-[96px]
`;

const Plate = tiwi(Column)`
  w-[560px]
  h-[488px]
  overflow-hidden
  rounded-[18px]
  corner-continuous
  bg-chrome
  translucent:bg-material
  border-hairline
  border-line-1
  shadow-floating
`;

const Divider = tiwi.view`
  w-full
  h-[0.5px]
  shrink-0
  bg-line-1
`;

//
// Component.
//

export const LauncherPlate: FC<LauncherPlateProps> = props => {
  const { label, field, children, testID } = props;

  return (
    <Layout role="none">
      {/* A press in the panel leaves the field its focus, which it loses only with the keyboard. */}
      <Plate isWindowMaterial isFloatingPanel role="dialog" aria-label={label} takesPointer testID={testID}>
        {field}
        <Divider role="none" />
        {children}
      </Plate>
    </Layout>
  );
};
