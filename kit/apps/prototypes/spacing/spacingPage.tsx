// The spacing comparison's page (T454; kit/docs/proposals/spacing.md): a switch between today's
// spacing and the four proposed scales, and five screens drawn with the set chosen (a window
// with its toolbar, sidebar and table; a form in a dialog; a menu; a list; a settings page), each
// with what moves on it against today. Under D, which has no 2, 6 or 10, the controls' own
// spacing that it cannot hold is drawn beside the list. Nothing in the library changes with the
// switch: the screens are this folder's copies.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import { SPACING_SETS, SpacingContext, TODAY, type SpacingScreen, type SpacingSetName } from "./spacing-sets.ts";
import { SpacingBends } from "./spacingBends.tsx";
import { SpacingDialog } from "./spacingDialog.tsx";
import { SpacingList } from "./spacingList.tsx";
import { SpacingMenu } from "./spacingMenu.tsx";
import { SpacingSettings } from "./spacingSettings.tsx";
import { SpacingWindow } from "./spacingWindow.tsx";

//
// Props.
//

interface SpacingPageProps {
  /** The set shown first. */
  readonly defaultSet: SpacingSetName;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-6
`;

const Head = tiwi(Column)`
  gap-2
`;

const Switcher = tiwi(Row)`
  items-center
  gap-3
`;

const SwitchLabel = tiwi.text`
  text-xs
  font-semibold
  text-primary
`;

const Summary = tiwi.text`
  w-[1800px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Screens = tiwi(Row)`
  items-start
  gap-6
`;

const Side = tiwi(Column)`
  gap-6
`;

const Screen = tiwi(Column)`
  gap-2
`;

const Caption = tiwi.text`
  text-xs
  text-tertiary
`;

const Moves = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const SpacingPage: FC<SpacingPageProps> = props => {
  const { defaultSet } = props;
  const [name, setName] = useState<SpacingSetName>(defaultSet);
  const set = SPACING_SETS.find(x => x.name === name) ?? TODAY;
  const moves = (screen: SpacingScreen, width: number) =>
    set.moves ? <Moves style={{ w: width }}>{set.moves[screen]}</Moves> : undefined;
  return (
    <SpacingContext.Provider value={set}>
      <Layout>
        <Head>
          <Switcher>
            <SwitchLabel><Tr>Spacing</Tr></SwitchLabel>
            <SegmentedControl label={t`Spacing`} options={SPACING_SETS.map(x => ({ value: x.name, label: x.label }))} value={name} onChange={setName} />
          </Switcher>
          <Summary>{set.summary}</Summary>
        </Head>
        <Screens>
          <Side>
            <Screen>
              <Caption><Tr>A window: toolbar, sidebar, table</Tr></Caption>
              <SpacingWindow />
              {moves("window", 780)}
            </Screen>
            <Screens>
              <Screen>
                <Caption><Tr>A form in a dialog</Tr></Caption>
                <SpacingDialog />
                {moves("dialog", 512)}
              </Screen>
              <Screen>
                <Caption><Tr>A menu</Tr></Caption>
                <SpacingMenu />
                {moves("menu", 248)}
              </Screen>
            </Screens>
          </Side>
          <Side>
            <Screen>
              <Caption><Tr>A settings page: grouped rows</Tr></Caption>
              <SpacingSettings />
              {moves("settings", 560)}
            </Screen>
            <Screens>
              <Screen>
                <Caption><Tr>A list</Tr></Caption>
                <SpacingList />
                {moves("list", 360)}
              </Screen>
              {set.name === "d" || set.name === "d24" ? <SpacingBends /> : undefined}
            </Screens>
          </Side>
        </Screens>
      </Layout>
    </SpacingContext.Provider>
  );
};
