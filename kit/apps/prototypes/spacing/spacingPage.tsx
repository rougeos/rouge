// The spacing comparison's page (T454; kit/docs/proposals/spacing.md): a switch between today's
// spacing and the three proposed scales, and five screens drawn with the set chosen (a window
// with its toolbar, sidebar and table; a form in a dialog; a menu; a list; a settings page).
// Nothing in the library changes with the switch: the screens are this folder's copies.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import { SPACING_SETS, SpacingContext, TODAY, type SpacingSetName } from "./spacing-sets.ts";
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
  w-[1100px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Screens = tiwi(Row)`
  items-start
  gap-6
`;

const Screen = tiwi(Column)`
  gap-2
`;

const Caption = tiwi.text`
  text-xs
  text-tertiary
`;

//
// Component.
//

export const SpacingPage: FC<SpacingPageProps> = props => {
  const { defaultSet } = props;
  const [name, setName] = useState<SpacingSetName>(defaultSet);
  const set = SPACING_SETS.find(x => x.name === name) ?? TODAY;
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
          <Screen>
            <Caption><Tr>A window: toolbar, sidebar, table</Tr></Caption>
            <SpacingWindow />
          </Screen>
          <Screen>
            <Caption><Tr>A settings page</Tr></Caption>
            <SpacingSettings />
          </Screen>
        </Screens>
        <Screens>
          <Screen>
            <Caption><Tr>A form in a dialog</Tr></Caption>
            <SpacingDialog />
          </Screen>
          <Screen>
            <Caption><Tr>A menu</Tr></Caption>
            <SpacingMenu />
          </Screen>
          <Screen>
            <Caption><Tr>A list</Tr></Caption>
            <SpacingList />
          </Screen>
        </Screens>
      </Layout>
    </SpacingContext.Provider>
  );
};
