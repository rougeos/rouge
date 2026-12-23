// Files' first drawing of the chooser (T644), again to stand beside the list (compare): radio buttons, the default named in
// its label, and a button that says what it will do. It goes when the owner has chosen.
import { useState, type FC } from "react";
import { Checkbox, Column, Dialog, RadioGroup, Row } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { Asked } from "./fixture.ts";

//
// Props.
//

interface OpenWithRadiosProps {
  readonly asked: Asked;
  readonly initialChoice?: string;
  readonly testID: string;
  readonly onDone: () => void;
}

//
// Style.
//

const Choices = tiwi(Column)`
  gap-3
`;

const TypeLine = tiwi(Row)`
  items-center
  gap-2
`;

const TypeLabel = tiwi.text`
  text-sm
  text-secondary
`;

const TypeName = tiwi.text`
  text-sm
`;

//
// Component.
//

export const OpenWithRadios: FC<OpenWithRadiosProps> = props => {
  const { asked, initialChoice, testID, onDone } = props;
  const { fileName, fileType, suggested, defaultId } = asked;
  const [chosen, setChosen] = useState(initialChoice ?? defaultId ?? "");
  const [isAlways, setIsAlways] = useState(false);

  return (
    <Dialog
      title={t`Open With`}
      description={t`Choose an app for “${fileName}”.`}
      confirmLabel={isAlways ? t`Set Default and Open` : t`Open Once`}
      isConfirmDisabled={!chosen}
      testID={testID}
      onConfirm={onDone}
      onCancel={onDone}
    >
      <Choices role="none">
        <TypeLine role="none">
          <TypeLabel><Tr>File type</Tr></TypeLabel>
          <TypeName>{fileType}</TypeName>
        </TypeLine>
        <RadioGroup
          label={t`Apps`}
          options={suggested.map(app => ({ value: app.id, label: app.id === defaultId ? t`${app.name} (default)` : app.name }))}
          value={chosen}
          testID={`${testID}-apps`}
          onChange={id => {
            setChosen(id);
            setIsAlways(false);
          }}
        />
        <Checkbox isChecked={isAlways} isDisabled={!chosen || chosen === defaultId} testID={`${testID}-always`} onChange={setIsAlways}>
          {t.string`Always use this app for this file type`}
        </Checkbox>
      </Choices>
    </Dialog>
  );
};
