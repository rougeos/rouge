// A section of the Store for the faint text comparison (T862): a heading with an action at its end,
// and two apps. The action's color is given: the accent, the accent's darker shade for text, or
// the primary ink, as the Store's newer drawing has it (T508).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { Column, Icon, Row } from "@rouge-kit/components";
import { bookOpen, chevronRight, music } from "@rouge-kit/icons";

//
// Constants.
//

const APPS = [
  { key: "radio", icon: music, tile: "blue", name: t`Orchid Radio`, purpose: t`Stations from everywhere` },
  { key: "atlas", icon: bookOpen, tile: "green", name: t`Star Atlas`, purpose: t`The night sky, up close` },
] as const;

//
// Props.
//

interface FaintStoreProps {
  readonly action: "accent" | "shade" | "primary";
}

//
// Style.
//

const Card = tiwi(Column)`
  gap-3
  w-full
  p-4
  rounded-xl
  corner-continuous
  bg-window-content
  border
  border-line-0
`;

const Heading = tiwi(Row)`
  items-center
  justify-between
`;

const Title = tiwi.text`
  text-xl
  font-semibold
  text-primary
`;

const Action = tiwi(Row)`
  items-center
  gap-1

  ${{
    ink: {
      accent: "text-accent",
      shade: `
        text-[#926a00]
        dark:text-accent
      `,
      primary: "text-primary",
    },
  }}
`;

const ActionText = tiwi.text`
  text-sm
  font-medium
`;

const Apps = tiwi(Row)`
  gap-4
`;

const App = tiwi(Row)`
  items-center
  gap-3
  flex-1
`;

const Tile = tiwi(Row)`
  items-center
  justify-center
  size-11
  rounded-lg
  corner-continuous
  text-white
  shrink-0

  ${{
    tile: {
      blue: "bg-[#2d54d3]",
      green: "bg-[#07825a]",
    },
  }}
`;

const Name = tiwi.text`
  text-sm
  font-medium
  text-primary
`;

const Purpose = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export const FaintStore: FC<FaintStoreProps> = props => {
  const { action } = props;
  return (
    <Card>
      <Heading>
        <Title role="heading"><Tr>This Week’s Picks</Tr></Title>
        <Action $ink={action}>
          <ActionText><Tr>See All</Tr></ActionText>
          <Icon icon={chevronRight} size={14} />
        </Action>
      </Heading>
      <Apps>
        {APPS.map(app => (
          <App key={app.key}>
            <Tile $tile={app.tile}><Icon icon={app.icon} size={22} /></Tile>
            <Column>
              <Name>{app.name}</Name>
              <Purpose>{app.purpose}</Purpose>
            </Column>
          </App>
        ))}
      </Apps>
    </Card>
  );
};
