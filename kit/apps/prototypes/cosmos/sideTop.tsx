// The top of the sidebar: the window's controls, Back, Forward and Reload, and the address.
import { useState, type FC } from "react";
import { Column, CommandIconButton, NavigationButtons, Row, WindowControl } from "@rouge-kit/components";
import { house, rotateCw } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Reload, SavedPageAgain } from "./commands.ts";
import { UrlPill } from "./urlPill.tsx";

//
// Props.
//

interface SideTopProps {
  /** The current page's address; none on a new tab. */
  readonly address: string | undefined;
  /** The pinned tab or bookmark has gone on from its saved page. */
  readonly isAway: boolean;
  readonly isPaletteOpen: boolean;
  readonly onPressAddress: () => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  shrink-0
  gap-1
  pb-3
`;

// As tall as a window's bar with large controls, so that the lights are where every window has them.
const Bar = tiwi(Row)`
  items-center
  h-11
  ps-4
  pe-2.5
  gap-1
`;

const Lights = tiwi(Row)`
  items-center
  -mx-1
`;

const Space = tiwi.view`
  flex-1
`;

const Address = tiwi(Row)`
  items-center
  gap-1
  px-2.5
`;

//
// Component.
//

export const SideTop: FC<SideTopProps> = props => {
  const { address, isAway, isPaletteOpen, onPressAddress } = props;
  const [isOver, setIsOver] = useState(false);

  return (
    <Layout role="none">
      <Bar role="none">
        <Lights role="group" aria-label={t`Window Controls`} onHoverChange={setIsOver}>
          <WindowControl kind="close" label={t`Close`} hasGlyph={isOver} />
          <WindowControl kind="minimize" label={t`Minimize`} hasGlyph={isOver} />
          <WindowControl kind="zoom" label={t`Zoom`} hasGlyph={isOver} />
        </Lights>
        <Space role="none" />
        <NavigationButtons testID="cosmos-navigation" />
        <CommandIconButton command={Reload} icon={rotateCw} testID="cosmos-reload" />
      </Bar>
      <Address role="none">
        <UrlPill address={address} isOpen={isPaletteOpen} onPress={onPressAddress} />
        {isAway && <CommandIconButton command={SavedPageAgain} icon={house} testID="cosmos-saved" />}
      </Address>
    </Layout>
  );
};
