import type { FC } from "react";
import { Button, Dialog, Section, SectionRow } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import type { Accounts, keyboard } from "@rouge-kit/system";
import { TypingLanguages } from "./typingLanguages.tsx";
import { useKeyboard } from "./useKeyboard.ts";

//
// Props.
//

export interface KeyboardPageProps {
  readonly accounts: Accounts;
  readonly keyboardSettings: typeof keyboard.settings;
}

//
// Component.
//

export const KeyboardPage: FC<KeyboardPageProps> = props => {
  const { accounts, keyboardSettings } = props;
  const { value, forgetRefusal, forgetting, changes, onCancelForget, onConfirmForget } = useKeyboard(keyboardSettings);
  const wordsNote = forgetRefusal?.kind === "unknown" || forgetting === "late" ? t`We couldn’t confirm that the words were removed.`
    : forgetRefusal ? t`The request to forget learned words could not be saved.`
    : forgetting === "done" ? t`The learned words were forgotten.`
    : undefined;

  return (
    <>
      {/* Always there: who has removed Pinyin can still have its words forgotten. */}
      {value.kind === "value" && (
        <Section title={t`Learned Words`} note={wordsNote} isStatus testID="settings-keyboard-words">
          <SectionRow label={t`Pinyin learns the words you choose`} detail={t`They are offered first the next time you type them.`}>
            <Button isDisabled={!changes?.onAskForget} testID="settings-keyboard-forget" onPress={changes?.onAskForget}>
              {forgetting === "pending" ? <Tr>Forgetting…</Tr> : <Tr>Forget Learned Words…</Tr>}
            </Button>
          </SectionRow>
        </Section>
      )}
      <TypingLanguages accounts={accounts} keyboardSettings={keyboardSettings} />
      {onConfirmForget && (
        <Dialog title={t`Forget Learned Words?`} loss="chosen" confirmLabel={t`Forget`} testID="settings-keyboard-asking"
          description={t`Pinyin goes back to the words it came with. You can’t undo this.`}
          onCancel={onCancelForget} onConfirm={onConfirmForget} />
      )}
    </>
  );
};
