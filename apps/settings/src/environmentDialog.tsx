import { useState, type FC } from "react";
import { Dialog, Section, SectionRow, Select, TextInput } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";
import { mayConfirm } from "@rouge-kit/react";
import type { DevelopmentEnvironment, EnvironmentImage } from "@rouge-kit/system/environments";
import { EnvironmentFolders } from "./environmentFolders.tsx";
import { useSettingsDialog } from "./useSettingsDialog.ts";

//
// Props.
//

interface EnvironmentDialogProps {
  readonly environment: DevelopmentEnvironment | undefined;
  readonly environments: readonly DevelopmentEnvironment[];
  readonly images: readonly EnvironmentImage[];
  readonly projects: string | undefined;
  readonly problem: Text | undefined;
  readonly isSaving: boolean;
  readonly isAvailable: boolean;
  readonly testID: string;
  readonly onSave: (name: string, image: string, folders: readonly string[]) => void;
  readonly onCancel: () => void;
}

//
// Style.
//

// The name fills its row in Add and the whole dialog in Rename.

//
// Component.
//

export const EnvironmentDialog: FC<EnvironmentDialogProps> = (props) => {
  const {
    environment,
    environments,
    images,
    projects,
    problem,
    isSaving,
    isAvailable,
    testID,
    onSave,
    onCancel,
  } = props;
  const [name, setName] = useState(environment?.name ?? "");
  useSettingsDialog(true);
  const [image, setImage] = useState(() => images.find((item) => item.isDefault)?.id ?? "");
  const [draft, setDraft] = useState<readonly string[]>(() => (projects ? [projects] : []));
  const trimmed = name.trim();
  const isTaken = environments.some((item) => item.id !== environment?.id && item.name === trimmed);
  const error = isTaken
    ? t`An environment already has this name.`
    : [...trimmed].length > 64
      ? t`Use a name with 64 characters or fewer.`
      : /\p{Cc}/u.test(trimmed)
        ? t`Choose a name without control characters.`
        : undefined;
  const canSave =
    isAvailable &&
    !isSaving &&
    !!trimmed &&
    !error &&
    (environment
      ? trimmed !== environment.name
      : draft.length > 0 && images.some((item) => item.id === image));
  const save = () => {
    if (!mayConfirm() || !canSave) {
      return;
    }
    onSave(trimmed, image, draft);
  };
  const nameField = (
    <TextInput
      label={t`Name`}
      value={name}
      placeholder={t`Example Project`}
      variant={environment ? "base" : "row"}
      error={error}
      isDisabled={isSaving}
      spelling="off"
      initialSelection={environment ? { start: 0, end: environment.name.length } : undefined}
      shouldAutoFocus
      testID={`${testID}-name`}
      onChange={setName}
      onSubmit={save}
    />
  );

  return (
    <Dialog
      title={environment ? t`Rename Environment` : t`Add Environment`}
      description={isSaving ? t`Saving…` : problem}
      confirmLabel={environment ? t`Rename` : t`Add`}
      cancelLabel={isSaving ? t`Hide` : undefined}
      isConfirmDisabled={!canSave}
      size={environment ? undefined : "regular"}
      isWide={environment === undefined}
      testID={`${testID}-edit`}
      onConfirm={save}
      onCancel={onCancel}
    >
      {environment ? (
        nameField
      ) : (
        <Section>
          <SectionRow label={t`Name`} isLabelOfControl>
            {nameField}
          </SectionRow>
          <SectionRow label={t`Base Image`} isLabelOfControl>
            <Select
              label={t`Base Image`}
              value={image}
              options={images.map((item) => ({ value: item.id, label: item.name }))}
              isDisabled={isSaving}
              testID={`${testID}-image`}
              onChange={setImage}
            />
          </SectionRow>
        </Section>
      )}
      {!environment && (
        <EnvironmentFolders
          folders={draft}
          isCreating
          isDisabled={isSaving}
          testID={`${testID}-draft`}
          onChange={setDraft}
        />
      )}
    </Dialog>
  );
};
