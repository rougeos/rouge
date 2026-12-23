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

  return (
    <StorageGroup title={t`Storage`} testID={testID}
      note={item.bytes === undefined ? t`Some measurements are missing. The total isn’t available yet.`
        : t`Shared resources are counted separately. The cache can grow again as you use the app.`}>
      {item.bytes !== undefined && <StorageRow title={t`Estimated Size on Disk`} value={storageSize(item.bytes)} isFirst testID={`${testID}-total`} />}
      <StorageRow title={t`App`} value={item.program === undefined ? t`Unknown` : storageSize(item.program)}
        isFirst={item.bytes === undefined} testID={`${testID}-program`} />
      {item.data !== undefined && <StorageRow title={t`Private Data`} detail={t`Saved work and preferences`}
        value={storageSize(item.data)} testID={`${testID}-data`} />}
      {item.cache !== undefined && <StorageRow title={t`Cache`} value={storageSize(item.cache)} testID={`${testID}-cache`} />}
      {item.temporary !== undefined && <StorageRow title={t`Temporary Files`} value={storageSize(item.temporary)} testID={`${testID}-temp`} />}
    </StorageGroup>
  );
};
