import type { FC } from "react";
import { AppIcon, Column, Link, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { AppActions } from "./appActions.tsx";
import type { Action, Listing, Stage, State } from "./useMarket.ts";

//
// Props.
//

export interface AppHeaderProps {
  readonly app: Listing;
  readonly state: State | undefined;
  readonly stage: Stage | undefined;
  readonly percent: number | undefined;
  readonly hasFailed: boolean;
  readonly isOffline: boolean;
  readonly isCompact: boolean;
  readonly onPublisher: (name: string) => void;
  readonly onChange: (action: Action) => void;
}

//
// Style.
//

// The buttons come and go in the icon's height, so that nothing under the header moves.
const Layout = tiwi(Row)`
  w-full
  items-start
  gap-4
`;

// An icon is drawn with a margin in its box: the tile's edge is on the page's.
const Picture = tiwi.view`
  shrink-0
  -m-2
`;

const Identity = tiwi(Column)`
  flex-1
  justify-center
  gap-1

  ${{
    compact: { yes: "min-h-[72px]", no: "min-h-20" },
  }}
`;

const Name = tiwi.text`
  text-2xl
  font-semibold
  text-primary
  whitespace-normal
  line-clamp-2
`;

const Line = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  line-clamp-2
`;

//
// Component.
//

export const AppHeader: FC<AppHeaderProps> = props => {
  const { app, state, stage, percent, hasFailed, isOffline, isCompact, onPublisher, onChange } = props;
  const { name, publisher, summary } = app;

  return (
    <Layout>
      <Picture role="none"><AppIcon icon={app.icon} size={isCompact ? 88 : 96} /></Picture>
      <Identity $compact={isCompact ? "yes" : "no"}>
        <Name role="heading">{name}</Name>
        {!!summary && <Line>{summary}</Line>}
        {publisher && (
          <Line>
            <Link label={t`All apps by ${publisher}`} testID="app-publisher" onPress={() => onPublisher(publisher)}>{publisher}</Link>
          </Line>
        )}
      </Identity>
      <AppActions name={name} isSystem={!!app.isSystem} state={state} stage={stage} percent={percent}
        hasFailed={hasFailed} isOffline={isOffline} onChange={onChange} />
    </Layout>
  );
};
