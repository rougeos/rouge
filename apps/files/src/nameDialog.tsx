import { useState, type FC } from "react";
import { CommandScope } from "@rouge-kit/commands";
import { Dialog, TextInput } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { nameProblem } from "./rename.ts";

//
// Props.
//

interface NameDialogProps {
  readonly folder: Text;
  readonly names: Pick<ReadonlySet<string>, "has">;
  readonly error: Text | undefined;
  readonly isSaving: boolean;
  readonly testID: string;
  readonly onChange: () => void;
  readonly onSave: (name: string) => void;
  readonly onCancel: () => void;
}

//
// Style.
//

const Problem = tiwi.text`
  text-xs
  text-danger
  whitespace-normal
`;

//
// Component.
//

export const NameDialog: FC<NameDialogProps> = props => {
  const { folder, names, error, isSaving, testID, onChange, onSave, onCancel } = props;
  const [name, setName] = useState("");
  const problem = error ?? (name ? nameProblem(names, name) : undefined);
  const canSave = !isSaving && name.length > 0 && !problem;
  const save = (next: string) => {
    // Return can follow a last keystroke before the dialog renders it.
    if (next === name ? canSave : !isSaving && !nameProblem(names, next)) {
      onSave(next);
    }
  };

  return (
    <CommandScope name="name" isModal>
      <Dialog
        title={t`New Folder`}
        description={t`Create a folder in “${folder}”.`}
        confirmLabel={t`Create`}
        isConfirmDisabled={!canSave}
        testID={testID}
        onConfirm={() => save(name)}
        onCancel={isSaving ? undefined : onCancel}
      >
        <TextInput
          key={isSaving ? "saving" : "editing"}
          label={t`Folder name`}
          value={name}
          placeholder={t`Name`}
          isInvalid={!!problem}
          isDisabled={isSaving}
          spelling="off"
          shouldAutoFocus
          testID={`${testID}-field`}
          onChange={value => {
            setName(value);
            onChange();
          }}
          onSubmit={save}
        />
        {problem ? <Problem role="status" testID={`${testID}-error`}>{problem}</Problem> : undefined}
      </Dialog>
    </CommandScope>
  );
};
