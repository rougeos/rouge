import type { FC } from "react";
import { Section, SectionRow } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { storageEstimate, storageSize } from "./storageSize.ts";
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
      <Section title={t`Storage`} testID={testID}
        note={t`You removed this app and kept its data. Its settings and saved work still take up space in your account.`}>
        <SectionRow label={t`Retained Data`} value={item.retained === undefined ? t`Unknown` : storageSize(item.retained)}
          testID={`${testID}-retained`} />
      </Section>
    );
  }

  const program = item.program === undefined ? undefined : storageSize(item.program);
  const amount = storageEstimate(item.bytes, item.program);
  return (
    <>
      <Section title={amount === undefined ? t`Storage · Unknown` : t`Storage · About ${amount}`}
        note={amount === undefined ? t`Some measurements are missing.` : t`Shared runtimes are counted once under Apps.`} testID={testID}>
        <SectionRow label={t`Program`} value={program === undefined ? t`Unknown` : t`About ${program}`}
          testID={`${testID}-program`} />
        <SectionRow label={t`Data`} value={item.bytes === undefined ? t`Unknown` : storageSize(item.bytes)}
          testID={`${testID}-total`} />
      </Section>
      <Section title={t`Data Breakdown`} testID={`${testID}-breakdown`}>
        <SectionRow label={t`Saved Work and Settings`} value={item.data === undefined ? t`Unknown` : storageSize(item.data)}
          testID={`${testID}-data`} />
        <SectionRow label={t`Cache`} value={item.cache === undefined ? t`Unknown` : storageSize(item.cache)}
          testID={`${testID}-cache`} />
        <SectionRow label={t`Temporary Files`} value={item.temporary === undefined ? t`Unknown` : storageSize(item.temporary)}
          testID={`${testID}-temp`} />
      </Section>
    </>
  );
};
