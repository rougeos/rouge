import { useState, type FC } from "react";
import { Column } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { AppAbout } from "./appAbout.tsx";
import { AppHeader } from "./appHeader.tsx";
import { AppInfo } from "./appInfo.tsx";
import { AppPermissions } from "./appPermissions.tsx";
import { AppPictures } from "./appPictures.tsx";
import { AppReleases } from "./appReleases.tsx";
import { AppSiblings } from "./appSiblings.tsx";
import { usesOf, type AppPicture } from "./appDetails.ts";
import type { Action, Listing, Stage, State } from "./useMarket.ts";

//
// Props.
//

interface AppPageProps {
  readonly app: Listing;
  readonly pictures: readonly AppPicture[];
  /** The publisher's other apps. */
  readonly siblings: readonly Listing[];
  readonly state: State | undefined;
  readonly stage: Stage | undefined;
  readonly percent: number | undefined;
  readonly hasFailed: boolean;
  readonly isOffline: boolean;
  readonly isCompact: boolean;
  /** There is room for a column beside the text. */
  readonly hasColumns: boolean;
  readonly onPublisher: (name: string) => void;
  readonly onSelect: (app: Listing) => void;
  readonly onEnlarge: (index: number) => void;
  readonly onChange: (action: Action) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  max-w-[960px]
  self-center
  gap-section
`;

const Body = tiwi.view`
  flex
  w-full
  items-start
  gap-section

  ${{
    column: {
      yes: "flex-row",
      no: "flex-col",
    },
  }}
`;

const Main = tiwi(Column)`
  gap-section

  ${{
    column: {
      yes: "flex-1",
      no: "w-full",
    },
  }}
`;

// The cards: under each other in a column of their own, or beside each other where there is none.
const Side = tiwi.view`
  flex
  items-start
  gap-section

  ${{
    column: {
      yes: `
        flex-col
        w-[256px]
        shrink-0
      `,
      no: `
        flex-row
        w-full
      `,
    },
  }}
`;

const Card = tiwi(Column)`
  ${{
    column: {
      yes: "w-full",
      no: `
        flex-1
        min-w-0
      `,
    },
  }}
`;

//
// Component.
//

/** The page of one app: what it is, what it looks like and what it does, with what it may do and the
 *  facts beside (T3124). */
export const AppPage: FC<AppPageProps> = props => {
  const { app, pictures, siblings, state, stage, percent, hasFailed, isOffline, isCompact, hasColumns, onPublisher, onSelect, onEnlarge, onChange } = props;
  const { publisher, description } = app;
  // What an update changes comes first, and stays there when the update is in: nothing moves then.
  const [hadUpdate] = useState(state === "new");
  const releases = app.details?.releases ?? [];
  const hasMain = pictures.length > 0 || !!description || releases.length > 0 || siblings.length > 0;
  const column = hasColumns && hasMain ? "yes" : "no";
  const isInstalled = state === "installed" || state === "new" || state === "ready";
  const notes = releases.length > 0 && <AppReleases releases={releases} />;

  return (
    <Layout>
      <AppHeader app={app} state={state} stage={stage} percent={percent} hasFailed={hasFailed} isOffline={isOffline} isCompact={isCompact}
        onPublisher={onPublisher} onChange={onChange} />
      <Body $column={column}>
        {hasMain && (
          <Main $column={column}>
            {pictures.length > 0 && <AppPictures pictures={pictures} height={isCompact ? 160 : 240} onEnlarge={onEnlarge} />}
            {hadUpdate && notes}
            {!!description && <AppAbout description={description} />}
            {!hadUpdate && notes}
            {publisher && siblings.length > 0 && (
              <AppSiblings publisher={publisher} apps={siblings} onSelect={onSelect} onPublisher={onPublisher} />
            )}
          </Main>
        )}
        <Side $column={column}>
          <Card $column={column}><AppPermissions uses={usesOf(app)} isInstalled={isInstalled} /></Card>
          <Card $column={column}><AppInfo app={app} isInstalled={isInstalled} /></Card>
        </Side>
      </Body>
    </Layout>
  );
};
