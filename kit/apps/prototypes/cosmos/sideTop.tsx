// The top of the sidebar: the window's controls, Back, Forward and Reload, and the address. The
// controls are as large as those of a window's bar.
import { useState, type FC } from "react";
import { Column, CommandIconButton, NavigationButtons, Row, Toolbar, WindowControl } from "@rouge-kit/components";
import { bookmarkCheck, bookmarkPlus, house, rotateCw, x } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Reload, SavedPageAgain, StopLoading, ToggleBookmark } from "./commands.ts";
import { UrlPill } from "./urlPill.tsx";

//
// Props.
//

interface SideTopProps {
  /** The current page's address; none on a new tab. */
  readonly address: string | undefined;
  /** The pinned tab or bookmark has gone on from its saved page. */
  readonly isAway: boolean;
  readonly isBookmarked: boolean;
  /** How far the page is, while it loads. */
  readonly load: number | undefined;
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

const Controls = tiwi(Row)`
  shrink-0
`;

const Address = tiwi(Column)`
  px-2.5
`;

//
// Component.
//

export const SideTop: FC<SideTopProps> = props => {
  const { address, isAway, isBookmarked, load, isPaletteOpen, onPressAddress } = props;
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
        <Controls role="none">
          <Toolbar label={t`Page`}>
            {isAway && <CommandIconButton command={SavedPageAgain} icon={house} testID="cosmos-saved" />}
            <NavigationButtons testID="cosmos-navigation" />
            {load === undefined
              ? <CommandIconButton command={Reload} icon={rotateCw} testID="cosmos-reload" />
              : <CommandIconButton command={StopLoading} icon={x} testID="cosmos-stop" />}
          </Toolbar>
        </Controls>
      </Bar>
      <Address role="none">
        <Toolbar label={t`Address`}>
          <UrlPill address={address} load={load} isOpen={isPaletteOpen} onPress={onPressAddress} />
          <CommandIconButton command={ToggleBookmark} icon={isBookmarked ? bookmarkCheck : bookmarkPlus} testID="cosmos-bookmark" />
        </Toolbar>
      </Address>
    </Layout>
  );
};
