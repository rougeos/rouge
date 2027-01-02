// Maintenance's Updates tab over every state of an update (T3233): where it stands, going back, and
// the channel as the approved page has it. No switch for fetching updates by itself: whether the
// computer does is the owner's open question.
import type { FC } from "react";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Column, Section, SectionRow } from "@rouge-kit/components";
import { thingOf } from "./catalog.ts";
import { GoBackRow } from "./goBackRow.tsx";
import { SettingRow } from "./settingRow.tsx";
import { UpdateStatusRow } from "./updateStatusRow.tsx";
import { useSettingValues } from "./useSettingValues.ts";
import { useUpdates } from "./useUpdates.ts";

//
// Constants.
//

// The channel's section as the catalog has it, with its note.
const CHANNEL = thingOf("updates").groups[2]!;

//
// Props.
//

interface UpdatesPageProps {
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-6
  w-full
  max-w-[620px]
  self-center
  px-6
`;

//
// Component.
//

export const UpdatesPage: FC<UpdatesPageProps> = props => {
  const { testID } = props;
  const { phase } = useUpdates();
  const { values, setValue } = useSettingValues();

  return (
    <Layout role="none">
      <Section testID={`${testID}-status`}>
        <UpdateStatusRow testID={`${testID}-status-row`} />
      </Section>
      <Section testID={`${testID}-previous`}>
        <GoBackRow testID={`${testID}-previous-row`} />
      </Section>
      <Section note={CHANNEL.footnote} testID={`${testID}-channel`}>
        {phase.kind === "broken" ? (
          <SectionRow label={t`Update Channel`} value={String(values.get(CHANNEL.items[0]!.id))} isDisabled />
        ) : (
          <SettingRow setting={CHANNEL.items[0]!} values={values} isMarked={false} testID={`${testID}-channel-row`} onChange={setValue} onOpenApp={() => {}} />
        )}
      </Section>
    </Layout>
  );
};
