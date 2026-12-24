// A dialog for the spacing review (T454): a still copy of the library's panel (dialog.tsx) with a
// short form in it. Its controls are large, as in every dialog (T286).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { Button, Checkbox, Column, Row, Select } from "@rouge-kit/components";
import { CopyField } from "./copyField.tsx";
import { useMeasures } from "./measures.ts";
import { SpaceMark } from "./spaceMark.tsx";

//
// Constants.
//

const FORMATS = [{ value: "pdf", label: t`PDF` }];

const TITLE_TO_TEXT = 8;
const TEXT_TO_BODY = 12;
const BETWEEN_BUTTONS = 8;
/** The heights the marks are placed by: a large control's, and the lines of the title and the text. */
const CONTROL = 28;
const TITLE = 24;
const TEXT = 17;

//
// Style.
//

const Panel = tiwi(Column)`
  relative
  w-96
  rounded-[20px]
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  text-primary
  ring-[0.5px]
  ring-line-2
  shadow-dialog
`;

const Title = tiwi.text`
  text-xl
  font-semibold
`;

const Description = tiwi.text`
  text-sm
  text-secondary
`;

const Body = tiwi(Column)`
  relative
  w-full
`;

const Actions = tiwi(Row)`
  justify-end
`;

const Slot = tiwi(Row)`
  relative
`;

//
// Component.
//

export const CopyDialog: FC = () => {
  const s = useMeasures();
  const body = s.dialogTop + TITLE + TITLE_TO_TEXT + TEXT + TEXT_TO_BODY;
  return (
    <Panel role="none" style={{ pt: s.dialogTop, pl: s.dialogEdge, pr: s.dialogEdge, pb: s.dialogEdge }}>
      <Title><Tr>Export</Tr></Title>
      <Description style={{ mt: TITLE_TO_TEXT }}><Tr>“Quarterly Report” will be saved as a copy.</Tr></Description>
      <Body style={{ mt: TEXT_TO_BODY, gap: s.dialogFields }}>
        <CopyField text={t`Quarterly Report`} size="large" />
        <Select label={t`Format`} options={FORMATS} defaultValue="pdf" size="large" />
        <Checkbox size="large">Include comments</Checkbox>
        <SpaceMark value={s.dialogFields} change="dialogFields" left={0} top={CONTROL} right={0} height={s.dialogFields} number="end" />
        <SpaceMark value={s.dialogFields} change="dialogFields" left={0} top={2 * CONTROL + s.dialogFields} right={0} height={s.dialogFields} number="end" />
      </Body>
      <Actions style={{ mt: s.dialogActions, gap: BETWEEN_BUTTONS }}>
        <Button size="large">Cancel</Button>
        <Slot>
          <Button size="large" variant="primary">Export</Button>
          <SpaceMark value={BETWEEN_BUTTONS} left={-BETWEEN_BUTTONS} top={0} width={BETWEEN_BUTTONS} height={CONTROL} number="above" />
        </Slot>
      </Actions>
      <SpaceMark value={s.dialogTop} change="dialogTop" left={0} top={0} right={0} height={s.dialogTop} number="end" />
      <SpaceMark value={TITLE_TO_TEXT} left={s.dialogEdge} top={s.dialogTop + TITLE} right={s.dialogEdge} height={TITLE_TO_TEXT} number="end" />
      <SpaceMark value={TEXT_TO_BODY} left={s.dialogEdge} top={body - TEXT_TO_BODY} right={s.dialogEdge} height={TEXT_TO_BODY} number="end" />
      <SpaceMark value={s.dialogActions} change="dialogActions" left={s.dialogEdge} bottom={s.dialogEdge + CONTROL} right={s.dialogEdge} height={s.dialogActions} number="end" />
      <SpaceMark value={s.dialogEdge} change="dialogEdge" left={0} bottom={0} right={0} height={s.dialogEdge} number="end" />
      <SpaceMark value={s.dialogEdge} change="dialogEdge" left={0} top={0} bottom={0} width={s.dialogEdge} number="above" />
      <SpaceMark value={s.dialogEdge} change="dialogEdge" right={0} top={0} bottom={0} width={s.dialogEdge} number="above" />
    </Panel>
  );
};
