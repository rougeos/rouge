// The apps that the typed text finds, at most a screenful (rankApps.ts), so they are plain rows. The
// selected one is in the accent, as in a menu; the focus stays in the field.
import type { FC } from "react";
import { AppIcon, Column, Icon, Row } from "@rouge-kit/components";
import { appWindow } from "@rouge-kit/icons";
import { Tr, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { ICON_SIZE } from "./iconSize.ts";
import type { LauncherApp } from "./useLauncherApps.ts";

//
// Props.
//

interface AppResultsProps {
  readonly apps: readonly LauncherApp[];
  /** The selected one's place in `apps`. */
  readonly selected: number;
  readonly testID: string;
  readonly onOpen: (app: LauncherApp) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  px-1.5
  py-1.5
`;

const Title = tiwi.text`
  h-7
  px-2.5
  pt-1.5
  text-xs
  font-semibold
  text-secondary-material
`;

const Item = tiwi(Row)`
  items-center
  h-8
  gap-2.5
  px-2.5
  rounded-md
  corner-continuous
  text-primary

  ${{
    selected: `
      bg-accent
      text-accent-ink
    `,
  }}
`;

const Name = tiwi.text`
  grow
  w-0
  text-sm
  truncate
`;

//
// Component.
//

export const AppResults: FC<AppResultsProps> = props => {
  const { apps, selected, testID, onOpen } = props;

  return (
    <Layout role="listbox" aria-label={t`Results`} testID={`${testID}-results`}>
      <Title role="none"><Tr>Apps</Tr></Title>
      {apps.map((app, i) => (
        <Item
          key={app.id}
          role="option"
          aria-label={app.name}
          aria-selected={i === selected}
          focusable={false}
          testID={`${testID}-${app.id}`}
          $selected={i === selected}
          onPress={() => onOpen(app)}
        >
          <AppIcon icon={app.icon} size={22} decodedSize={ICON_SIZE} standIn={<Icon icon={appWindow} size={18} />} />
          <Name role="none">{app.name}</Name>
        </Item>
      ))}
    </Layout>
  );
};
