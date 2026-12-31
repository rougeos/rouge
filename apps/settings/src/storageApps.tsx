// All apps in this reading. T279 tracks virtualized groups for long collections.
import type { FC } from "react";
import { Section, SectionRow } from "@rouge-kit/components";
import { appWindow, archive, box } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { StoragePage } from "./storageBreakdown.tsx";
import { storageAppBytes, storageEstimate, storageSize } from "./storageSize.ts";
import { StorageTile } from "./storageTile.tsx";
import type { StorageReport } from "./useStorage.ts";

//
// Props.
//

interface StorageAppsProps {
  readonly report: StorageReport;
  readonly testID: string;
  readonly onOpen: (page: StoragePage) => void;
}

//
// Component.
//

export const StorageApps: FC<StorageAppsProps> = props => {
  const { report, testID, onOpen } = props;
  const { account, apps, sharedRuntimes, programBytes } = report;

  const data = account.appData === undefined ? undefined : storageSize(account.appData);
  const programs = programBytes === undefined ? undefined : storageSize(programBytes);
  const shared = sharedRuntimes === undefined ? undefined : storageSize(sharedRuntimes);
  const bytes = storageAppBytes(report);
  const total = bytes === undefined ? undefined : storageSize(bytes);
  const note = data === undefined || programs === undefined || shared === undefined
    ? t`Some measurements are missing. Open an app to see the available figures.`
    : t`Your account holds ${data} of app data. Programs use ${programs} and shared runtimes use ${shared}.`;

  return (
    <Section title={total === undefined ? t`Apps · Unknown` : t`Apps · ${total}`} note={note} testID={testID}>
      {apps.map(app => {
        const amount = app.isInstalled ? storageEstimate(app.bytes, app.program) : undefined;
        const value = app.isInstalled
          ? amount === undefined ? t`Unknown` : t`About ${amount}`
          : app.retained === undefined ? t`Unknown` : storageSize(app.retained);
        return (
          <SectionRow key={app.id} label={app.name} detail={app.isInstalled ? undefined : t`Removed, data kept`} value={value}
            picture={<StorageTile icon={app.isInstalled ? appWindow : archive} hue={app.isInstalled ? "indigo" : "silver"} />}
            testID={`${testID}-${app.id}`} onPress={() => onOpen({ kind: "app", id: app.id })} />
        );
      })}
      <SectionRow label={t`Shared Runtimes and Extensions`} picture={<StorageTile icon={box} />}
        value={shared === undefined ? t`Unknown` : shared}
        testID={`${testID}-shared`} />
    </Section>
  );
};
