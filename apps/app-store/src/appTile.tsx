import type { FC } from "react";
import { AppIcon, Button, Column, Icon, Pressable, Row, Spinner } from "@rouge-kit/components";
import { chevronRight } from "@rouge-kit/icons";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { SettledButton } from "./settledButton.tsx";
import type { Listing } from "./useMarket.ts";

//
// Props.
//

interface AppTileProps {
  readonly app: Listing;
  readonly rank?: number;
  readonly isBusy?: boolean;
  readonly percent?: number;
  readonly status?: Text;
  readonly showsPublisher?: boolean;
  /** The app has been asked to open and has not answered. */
  readonly isOpening?: boolean;
  /** Open came to the row while the person looked at it. */
  readonly isOpenInPlaceOfAnother?: boolean;
  readonly onPress: () => void;
  /** Where given, Open stands at the row's end. */
  readonly onOpen?: () => void;
}

//
// Style.
//

// A row with Open holds two controls side by side, so the card is drawn around both.
const Card = tiwi(Row)`
  flex-1
  items-center
  px-3
  rounded-xl
  corner-continuous
  bg-fill-1
`;

const Tile = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  flex-1
  items-center
  gap-3
  p-3
  rounded-xl
  corner-continuous
  active:bg-fill-3
  focus-visible:ring-2
  ring-focus-ring

  ${{
    framing: {
      // The card around it has the side padding, so that both kinds of row share a line evenly.
      card: "px-0",
      alone: "bg-fill-1",
    },
  }}
`;

const Meter = tiwi(Row)`
  items-center
  shrink-0
  gap-1
`;

const Share = tiwi.text`
  text-sm
  text-primary
  font-semibold
`;

const Rank = tiwi.text`
  w-5
  text-center
  text-[17px]
  leading-6
  font-semibold
  text-secondary
`;

const Copy = tiwi(Column)`
  flex-1
  min-w-0
  gap-0.5
`;

const Name = tiwi.text`
  text-[15px]
  leading-5
  font-semibold
  text-primary
  truncate
`;

const Summary = tiwi.text`
  text-[13px]
  leading-[18px]
  text-secondary
  truncate
`;

//
// Component.
//

export const AppTile: FC<AppTileProps> = props => {
  const { app, rank, isBusy, percent, status, showsPublisher, isOpening, isOpenInPlaceOfAnother, onPress, onOpen } = props;
  const { name, publisher, summary } = app;
  const detail = showsPublisher && publisher ? status ? t`${publisher} · ${status}` : publisher : status;
  const description = summary && detail ? t`${summary}. ${detail}` : detail || summary;
  const tile = (
    <Tile label={rank ? t`${rank}. ${name}` : name} description={description} $framing={onOpen ? "card" : "alone"} onPress={onPress}>
      {rank && <Rank>{rank}</Rank>}
      <AppIcon icon={app.icon} size={showsPublisher ? 52 : 44} />
      <Copy>
        <Name>{name}</Name>
        {!!summary && <Summary>{summary}</Summary>}
        {!!detail && <Summary>{detail}</Summary>}
      </Copy>
      {isBusy && (
        <Meter role="none">
          {percent !== undefined && <Share>{t`${percent}%`}</Share>}
          <Spinner size={32} tone="accent" label={status} value={percent === undefined ? undefined : percent / 100} />
        </Meter>
      )}
      {!onOpen && <Icon icon={chevronRight} size={14} className="text-secondary" />}
    </Tile>
  );
  return !onOpen ? tile : (
    <Card role="none">
      {tile}
      <SettledButton variant="base" isPill isInPlaceOfAnother={!!isOpenInPlaceOfAnother} isDisabled={!!isOpening}
        label={t`Open ${name}`} onPress={onOpen}><Tr>Open</Tr></SettledButton>
    </Card>
  );
};
