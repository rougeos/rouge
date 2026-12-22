// A form in a dialog for the spacing comparison (T454): a copy of the library's dialog panel
// (dialog.tsx: its surface, title, description, body and buttons) holding the Tasks app's new task
// form (newTaskDialog.tsx), with its spacing from the set in use (spacing-sets.ts). The controls
// are the library's, large as in every dialog (T286). Drawn in place, not modal.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { Button, Checkbox, Column, Row, Select, TextArea, TextInput } from "@rouge-kit/components";
import { useSpacing } from "./spacing-sets.ts";

//
// Constants.
//

const AREAS = [
  { value: "kit", label: t`Framework` },
  { value: "os", label: t`Base System` },
  { value: "apps", label: t`Apps` },
];

//
// Style.
//

// dialog.tsx's Panel, its padding set from the spacing set.
const Panel = tiwi(Column)`
  w-[512px]
  rounded-[20px]
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  text-primary
  border-hairline
  border-line-2
  shadow-dialog
`;

const Title = tiwi.text`
  text-xl
  font-semibold
  truncate
`;

const Description = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
`;

const Body = tiwi(Column)`
  w-full
`;

const Form = tiwi(Column)`
  w-full
`;

const Field = tiwi(Column)`
  w-full
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const Actions = tiwi(Row)`
  justify-end
`;

//
// Component.
//

export const SpacingDialog: FC = () => {
  const s = useSpacing();
  return (
    <Panel role="dialog" aria-label={t`New Task`} style={{ pt: s.dialogTop, pl: s.dialogSide, pr: s.dialogSide, pb: s.dialogBottom }}>
      <Title><Tr>New Task</Tr></Title>
      <Description style={{ mt: s.titleToText }}><Tr>The area's coordinator picks it up and gives it to an agent.</Tr></Description>
      <Body style={{ mt: s.textToBody, gap: s.bodyGap }}>
        <Form role="none" style={{ gap: s.fieldGap }}>
          <Field role="none" style={{ gap: s.labelToField }}>
            <Label><Tr>Title</Tr></Label>
            <TextInput label={t`Title`} placeholder={t`What needs doing`} size="large" />
          </Field>
          <Field role="none" style={{ gap: s.labelToField }}>
            <Label><Tr>Area</Tr></Label>
            <Select label={t`Area`} options={AREAS} defaultValue="kit" size="large" />
          </Field>
          <Field role="none" style={{ gap: s.labelToField }}>
            <Label><Tr>Goal</Tr></Label>
            <TextArea label={t`Goal`} placeholder={t`Optional: what done looks like`} minLines={3} maxLines={8} size="large" />
          </Field>
        </Form>
        <Checkbox label={t`Start at once`} size="large" isInitiallyChecked>{t.string`Start at once`}</Checkbox>
      </Body>
      <Actions style={{ mt: s.bodyToActions, gap: s.controlsGap }}>
        <Button size="large" isCancel>{t`Cancel`}</Button>
        <Button size="large" variant="primary" isDefault>{t`Create`}</Button>
      </Actions>
    </Panel>
  );
};
