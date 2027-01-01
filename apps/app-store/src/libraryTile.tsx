// An installed app in Library, with its way to open it (T3034).
import { useState, type FC } from "react";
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
  /** A job is at work on the app. */
  readonly isBusy: boolean;
  readonly percent: number | undefined;
  readonly onPress: () => void;
}

//
// Component.
//

export const LibraryTile: FC<LibraryTileProps> = props => {
  const { app, status, showsPublisher, isBusy, percent, onPress } = props;
  const { availability, status: opening, open } = useOpenApp(app.id);
  // Open that comes once a job has ended takes no press that was meant for the row.
  const [hadJob, setHadJob] = useState(false);
  if (isBusy && !hadJob) setHadJob(true);

  return (
    <AppTile
      app={app}
      status={opening === "failed" ? t`Couldn’t open` : opening === "unanswered" ? t`May still open` : status}
      showsPublisher={showsPublisher}
      isBusy={isBusy}
      percent={percent}
      isOpening={opening === "opening"}
      isOpenInPlaceOfAnother={hadJob}
      onPress={onPress}
      onOpen={availability === "open" && !isBusy ? open : undefined}
    />
  );
};
