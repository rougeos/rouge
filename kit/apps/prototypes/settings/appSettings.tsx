// The settings an app has of its own, first on its page (T3109, D578): the rows the app describes,
// drawn by Settings. Before their values are known each row stands in its place with an empty
// control of the same width, so nothing moves when they arrive. Where they cannot be read, this
// section alone says so.
import type { FC } from "react";
import { Button, Section, SectionRow, Select } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import type { Setting } from "./catalog.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { useAppSettings } from "./useAppSettings.ts";

//
// Props.
//

interface AppSettingsProps {
  readonly appId: string;
  readonly appName: string;
  readonly settings: readonly Setting[];
  readonly values: ReadonlyMap<string, SettingValue>;
  readonly markedId: string | undefined;
  readonly testID: string;
  readonly onChange: (id: string, value: SettingValue) => void;
}

//
// Style.
//

/** Every pop-up here is as wide, with a value or without one. */
const CONTROL_WIDTH = 88;

//
// Component.
//

export const AppSettings: FC<AppSettingsProps> = props => {
  const { appId, appName, settings, values, markedId, testID, onChange } = props;
  const { status, retry } = useAppSettings(appId);

  return (
    <Section title={t`Settings`} testID={testID}>
      {status === "unreadable" ? (
        <SectionRow label={t`${appName}’s settings can’t be read.`} testID={`${testID}-unreadable`}>
          <Button testID={`${testID}-retry`} onPress={retry}><Tr>Try Again</Tr></Button>
        </SectionRow>
      ) : settings.map(({ id, title, control }) => (
        <SectionRow key={id} label={title} isLabelOfControl isMarked={id === markedId} testID={`${testID}-${id}`}>
          <Select label={title} width={CONTROL_WIDTH} isDisabled={status === "loading"} testID={`${testID}-${id}-select`}
            options={control.kind === "select" ? control.options.map((o) => ({ value: o, label: o })) : []}
            value={status === "loading" ? "" : String(values.get(id))} onChange={(v) => onChange(id, v)} />
        </SectionRow>
      ))}
    </Section>
  );
};
