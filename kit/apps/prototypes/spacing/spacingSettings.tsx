// A settings page for the spacing comparison (T454): a window whose content is a page of grouped
// rows, as in the settings prototype (T372; the owner, 2026-12-23: "can you show grouped rows like
// we have in the settings prototype"), its controls small as there. The page's edge is the Tasks
// app's details pane's (details.tsx). The spacing comes from the set in use (spacing-sets.ts); the
// controls and the frame are the library's.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { Button, Column, Select, Switch, TextInput, WindowFrame } from "@rouge-kit/components";
import { SpacingFormGroup } from "./spacingFormGroup.tsx";
import { SpacingFormRow } from "./spacingFormRow.tsx";
import { useSpacing } from "./spacing-sets.ts";

//
// Constants.
//

const THEMES = [
  { value: "auto", label: t`Automatic` },
  { value: "light", label: t`Light` },
  { value: "dark", label: t`Dark` },
];

//
// Style.
//

const Page = tiwi(Column)`
  w-full
`;

const NameBox = tiwi(Column)`
  w-[180px]
`;

const Value = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export const SpacingSettings: FC = () => {
  const s = useSpacing();
  return (
    <WindowFrame title={t`Settings`} width={560} height={430}>
      <Page style={{ pl: s.pageX, pr: s.pageX, pt: s.pageTop, pb: s.pageBottom, gap: s.sectionGap }}>
        <SpacingFormGroup title={t`General`} footnote={undefined}>
          <SpacingFormRow label={t`Device Name`} description={undefined} isFirst>
            <NameBox><TextInput label={t`Device Name`} defaultValue="Workstation" size="small" /></NameBox>
          </SpacingFormRow>
          <SpacingFormRow label={t`Appearance`} description={undefined} isFirst={false}>
            <Select label={t`Appearance`} options={THEMES} defaultValue="auto" size="small" />
          </SpacingFormRow>
          <SpacingFormRow label={t`Open at Login`} description={t`Starts with your session`} isFirst={false}>
            <Switch label={t`Open at Login`} size="small" isInitiallyChecked />
          </SpacingFormRow>
        </SpacingFormGroup>
        <SpacingFormGroup title={t`Storage`} footnote={t`Snapshots older than a month are removed when space runs low. Your files are never removed.`}>
          <SpacingFormRow label={t`Used`} description={undefined} isFirst>
            <Value><Tr>128 GB of 512 GB</Tr></Value>
          </SpacingFormRow>
          <SpacingFormRow label={t`Snapshots`} description={t`12, the oldest from last week`} isFirst={false}>
            <Button size="small">{t`Remove Snapshots…`}</Button>
          </SpacingFormRow>
        </SpacingFormGroup>
      </Page>
    </WindowFrame>
  );
};
