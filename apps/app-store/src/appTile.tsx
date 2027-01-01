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
  readonly isBusy?: boolean;
  readonly percent?: number;
  /** Its status says what went wrong. */
  readonly isFailed?: boolean;
  /** The row that it is in draws the ground, and has buttons where the chevron would be. */
  readonly isGrouped?: boolean;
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
  active:bg-fill-3
  focus-visible:ring-2
  ring-focus-ring
  ${{ grouped: { yes: "", no: "bg-fill-1" } }}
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

const Problem = tiwi.text`
  text-[13px]
  leading-[18px]
  text-danger
  truncate
`;

//
// Component.
//

export const AppTile: FC<AppTileProps> = props => {
  const { app, rank, isBusy, percent, isFailed, isGrouped, status, showsPublisher, onPress } = props;
  const { name, publisher, summary } = app;
  const detail = showsPublisher && publisher ? status ? t`${publisher} · ${status}` : publisher : status;
  const description = summary && detail ? t`${summary}. ${detail}` : detail || summary;
  return (
    <Tile label={rank ? t`${rank}. ${name}` : name} description={description} $grouped={isGrouped ? "yes" : "no"}
      onPress={onPress}>
      {rank && <Rank>{rank}</Rank>}
      <AppIcon icon={app.icon} size={showsPublisher ? 52 : 44} />
      <Copy>
        <Name>{name}</Name>
        {!!summary && <Summary>{summary}</Summary>}
        {!!detail && (isFailed ? <Problem>{detail}</Problem> : <Summary>{detail}</Summary>)}
      </Copy>
      {isBusy && (
        <Meter role="none">
          {percent !== undefined && <Share>{t`${percent}%`}</Share>}
          <Spinner size={32} tone="accent" label={status} value={percent === undefined ? undefined : percent / 100} />
        </Meter>
      )}
      {!isGrouped && <Icon icon={chevronRight} size={14} className="text-secondary" />}
    </Tile>
  );
};
