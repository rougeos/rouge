import type { FC } from "react";
import { AppIcon, Column, Icon, Pressable, Row, Spinner } from "@rouge-kit/components";
import { chevronRight } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { Listing } from "./useMarket.ts";

//
// Props.
//

interface AppTileProps {
  readonly app: Listing;
  readonly rank?: number;
  /** It can't be used as things are: drawn gray, and still opens to say why. */
  readonly isUnavailable?: boolean;
  readonly isBusy?: boolean;
  readonly percent?: number;
  readonly status?: Text;
  readonly showsPublisher?: boolean;
  readonly onPress: () => void;
}

//
// Style.
//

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
  bg-fill-1
  active:bg-fill-3
  focus-visible:ring-2
  ring-focus-ring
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

const Art = tiwi(AppIcon)`
  ${{
    unavailable: `opacity-40`,
  }}
`;

const Name = tiwi.text`
  text-[15px]
  leading-5
  font-semibold
  text-primary
  truncate

  ${{
    unavailable: `text-secondary`,
  }}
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
  const { app, rank, isUnavailable, isBusy, percent, status, showsPublisher, onPress } = props;
  const { name, publisher, summary } = app;
  const detail = showsPublisher && publisher ? status ? t`${publisher} · ${status}` : publisher : status;
  const description = summary && detail ? t`${summary}. ${detail}` : detail || summary;
  return (
    <Tile label={rank ? t`${rank}. ${name}` : name}
      description={isUnavailable ? t`Unavailable. ${description}` : description} onPress={onPress}>
      {rank && <Rank>{rank}</Rank>}
      <Art icon={app.icon} size={showsPublisher ? 52 : 44} $unavailable={isUnavailable} />
      <Copy>
        <Name $unavailable={isUnavailable}>{name}</Name>
        {!!summary && <Summary>{summary}</Summary>}
        {!!detail && <Summary>{detail}</Summary>}
      </Copy>
      {isBusy && (
        <Meter role="none">
          {percent !== undefined && <Share>{t`${percent}%`}</Share>}
          <Spinner size={32} tone="accent" label={status} value={percent === undefined ? undefined : percent / 100} />
        </Meter>
      )}
      <Icon icon={chevronRight} size={14} className="text-secondary" />
    </Tile>
  );
};
