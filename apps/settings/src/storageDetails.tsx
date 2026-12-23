// One section in T372's app page, including for an app with only data left.
import type { FC } from "react";
import { t } from "@rouge-kit/intl";
import { StorageGroup } from "./storageGroup.tsx";
import { StorageRow } from "./storageRow.tsx";
import { storageSize } from "./storageSize.ts";
import type { AppStorage } from "./useStorage.ts";

//
// Props.
//

interface StorageDetailsProps {
  readonly item: AppStorage;
  readonly testID: string;
}

//
// Component.
//

export const StorageDetails: FC<StorageDetailsProps> = props => {
  const { item, testID } = props;

  if (!item.isInstalled) {
    return (
      <StorageGroup title={t`Storage`} testID={testID}
        note={t`You removed this app and kept its data. Its settings and saved work still take up space in your account.`}>
        <StorageRow title={t`Retained Data`} value={item.retained === undefined ? t`Unknown` : storageSize(item.retained)}
          isFirst testID={`${testID}-retained`} />
      </StorageGroup>
    );
  }

  const amount = item.bytes === undefined ? undefined : storageSize(item.bytes);
  return (
    <>
      <StorageGroup title={amount === undefined ? t`App Data` : t`App Data · ${amount}`}
        note={item.bytes === undefined ? t`Some measurements are missing. The total isn’t available yet.` : undefined}
        testID={testID}>
        <StorageRow title={t`Saved Work and Settings`} value={item.data === undefined ? t`Unknown` : storageSize(item.data)}
          isFirst testID={`${testID}-data`} />
        <StorageRow title={t`Cache`} value={item.cache === undefined ? t`Unknown` : storageSize(item.cache)}
          testID={`${testID}-cache`} />
        <StorageRow title={t`Temporary Files`} value={item.temporary === undefined ? t`Unknown` : storageSize(item.temporary)}
          testID={`${testID}-temp`} />
      </StorageGroup>
      <StorageGroup title={t`Estimated Installation Size`} testID={`${testID}-estimate`}
        note={t`Shared runtimes and extensions are listed separately in Storage.`}>
        <StorageRow title={t`Program`} value={item.program === undefined ? t`Unknown` : storageSize(item.program)}
          isFirst testID={`${testID}-program`} />
      </StorageGroup>
    </>
  );
};
