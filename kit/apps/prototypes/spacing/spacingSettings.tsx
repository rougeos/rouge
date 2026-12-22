// A settings page for the spacing comparison (T454): a window whose content is a page, as the
// Tasks app's details pane is (details.tsx: its edge, the space between its sections, its rows of
// label and value, its notice), with sections of controls. Its spacing comes from the set in use
// (spacing-sets.ts); the controls and the frame are the library's.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { Button, Column, Icon, Row, Select, Switch, TextInput, WindowFrame } from "@rouge-kit/components";
import { info } from "@rouge-kit/icons";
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

const Section = tiwi(Column)`
  w-full
`;

const SectionTitle = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const SectionBody = tiwi(Column)`
  w-full
`;

const Rows = tiwi(Column)`
  w-full
`;

const FieldRow = tiwi(Row)`
  items-center
  w-full
`;

const Label = tiwi.text`
  w-[132px]
  shrink-0
  text-xs
  text-secondary
  truncate
`;

const Control = tiwi(Row)`
  items-center
  grow
  min-w-0
`;

const Value = tiwi.text`
  text-xs
  text-primary
  truncate
`;

const Notice = tiwi(Row)`
  items-start
  w-full
  rounded-lg
  corner-continuous
  bg-fill-1
`;

const NoticeIcon = tiwi(Row)`
  pt-0.5
  text-secondary
`;

const NoticeText = tiwi.text`
  grow
  w-0
  whitespace-normal
  text-xs
  text-primary
`;

const Actions = tiwi(Row)`
  items-center
`;

//
// Component.
//

export const SpacingSettings: FC = () => {
  const s = useSpacing();
  const section = { gap: s.titleToRows };
  const body = { gap: s.fieldGap };
  return (
    <WindowFrame title={t`Settings`} width={560} height={430}>
      <Page style={{ pl: s.pageX, pr: s.pageX, pt: s.pageTop, pb: s.pageBottom, gap: s.sectionGap }}>
        <Section style={section}>
          <SectionTitle><Tr>General</Tr></SectionTitle>
          <SectionBody style={body}>
            <Rows style={{ gap: s.controlsGap }}>
              <FieldRow style={{ gap: s.labelToValue }}>
                <Label><Tr>Device name</Tr></Label>
                <Control><TextInput label={t`Device name`} defaultValue="Workstation" /></Control>
              </FieldRow>
              <FieldRow style={{ gap: s.labelToValue }}>
                <Label><Tr>Appearance</Tr></Label>
                <Control><Select label={t`Appearance`} options={THEMES} defaultValue="auto" width={160} /></Control>
              </FieldRow>
              <FieldRow style={{ gap: s.labelToValue }}>
                <Label><Tr>Open at login</Tr></Label>
                <Control><Switch label={t`Open at login`} isInitiallyChecked /></Control>
              </FieldRow>
            </Rows>
          </SectionBody>
        </Section>
        <Section style={section}>
          <SectionTitle><Tr>Storage</Tr></SectionTitle>
          <SectionBody style={body}>
            <Rows style={{ gap: s.infoRowGap }}>
              <FieldRow style={{ gap: s.labelToValue }}>
                <Label><Tr>Used</Tr></Label>
                <Value><Tr>128 GB of 512 GB</Tr></Value>
              </FieldRow>
              <FieldRow style={{ gap: s.labelToValue }}>
                <Label><Tr>Snapshots</Tr></Label>
                <Value><Tr>12, the oldest from last week</Tr></Value>
              </FieldRow>
            </Rows>
            <Notice style={{ pl: s.boxX, pr: s.boxX, pt: s.boxY, pb: s.boxY, gap: s.iconGap }}>
              <NoticeIcon><Icon icon={info} size={14} /></NoticeIcon>
              <NoticeText><Tr>Snapshots older than a month are removed when space runs low. Your files are never removed.</Tr></NoticeText>
            </Notice>
            <Actions style={{ gap: s.controlsGap }}>
              <Button>{t`Remove Snapshots…`}</Button>
              <Button>{t`Show Files`}</Button>
            </Actions>
          </SectionBody>
        </Section>
      </Page>
    </WindowFrame>
  );
};
