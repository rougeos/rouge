// A person or a computer at the top of its pane: a large disc (initials) or tile, a name, a line
// under it, and the one action at the end (Edit… for a person). Used for You and for About This
// Computer, whose lines under the name are the model, the processor, the memory and the version.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Icon as IconData } from "@rouge-kit/icons";
import { Button, Column, Row } from "@rouge-kit/components";
import type { Hue } from "./catalog.ts";
import { AreaTile } from "./areaTile.tsx";

//
// Props.
//

interface PersonCardProps {
  readonly name: string;
  readonly lines: readonly string[];
  readonly initials: string | undefined;
  readonly tile: { readonly icon: IconData; readonly hue: Hue } | undefined;
  readonly action: string | undefined;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-3.5
  w-full
  py-3
`;

const Disc = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  size-14
  rounded-full
  bg-linear-to-b
  from-[#B9C0C8]
  to-[#7E858E]
`;

const DiscText = tiwi.text`
  text-xl
  font-semibold
  text-white
`;

const Texts = tiwi(Column)`
  grow
  shrink
  gap-0.5
`;

const Name = tiwi.text`
  text-base
  font-semibold
  text-primary
`;

const Line = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
`;

//
// Component.
//

export const PersonCard: FC<PersonCardProps> = props => {
  const { name, lines, initials, tile, action, testID } = props;

  return (
    <Layout role="group" aria-label={name} testID={testID}>
      {initials != null ? <Disc role="none"><DiscText>{initials}</DiscText></Disc> : null}
      {tile != null ? <AreaTile icon={tile.icon} hue={tile.hue} size="large" /> : null}
      <Texts role="none">
        <Name>{name}</Name>
        {lines.map((l) => <Line key={l}>{l}</Line>)}
      </Texts>
      {action != null ? <Button testID={`${testID}-action`}>{action}</Button> : null}
    </Layout>
  );
};
