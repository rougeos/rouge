// An installed app in Library, with its way to open it (T3034).
import type { FC } from "react";
import { t, type Text } from "@rouge-kit/intl";
import { AppTile } from "./appTile.tsx";
import type { Listing } from "./useMarket.ts";
import { useOpenApp } from "./useOpenApp.ts";

//
// Props.
//

interface LibraryTileProps {
  readonly app: Listing;
  readonly status?: Text;
  readonly showsPublisher?: boolean;
  readonly onPress: () => void;
}

//
// Component.
//

export const LibraryTile: FC<LibraryTileProps> = props => {
  const { app, status, showsPublisher, onPress } = props;
  const { availability, status: opening, open } = useOpenApp(app.id);

  return (
    <AppTile
      app={app}
      status={opening === "failed" ? t`Couldn’t open` : opening === "unanswered" ? t`May still open` : status}
      showsPublisher={showsPublisher}
      isOpening={opening === "opening"}
      onPress={onPress}
      onOpen={availability === "open" ? open : undefined}
    />
  );
};
