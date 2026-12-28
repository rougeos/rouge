import { useState, type FC } from "react";
import {
  Button, Column, Dialog, IconButton, Menu, Row, Section, SectionRow, type MenuEntry,
} from "@rouge-kit/components";
import { ellipsis, plus } from "@rouge-kit/icons";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { isolated, type AddedMethod } from "@rouge-kit/system";
import { useKeyboard } from "./useKeyboard.ts";

//
// Constants.
//

// What can be added. Layouts join them when the desktop can have several (T1797).
const KNOWN = ["korean", "pinyin"];

//
// Functions.
//

function wordsOf(method: AddedMethod): { readonly name: Text; readonly detail?: Text } {
  if ("typing" in method && method.typing === "korean") {
    return { name: t`Korean` };
  }
  if ("typing" in method && method.typing === "pinyin") {
    return { name: t`Pinyin`, detail: t`Chinese, Simplified` };
  }
  return { name: isolated("typing" in method ? method.typing : method.layout), detail: t`Not available on this computer` };
}

//
// Props.
//

export interface KeyboardPageProps {
  /** The name of the account's own layout. Undefined is not known. */
  readonly layout: Text | undefined;
  /** Previews only: this keyboard's menu open, or the one that adds. */
  readonly initialMenu?: "add" | "korean" | "pinyin";
  /** Previews only: the question about the learned words open. */
  readonly isInitiallyAsking?: boolean;
}

//
// Style.
//

const Keyboards = tiwi(Column)`
  w-full
  gap-fields
`;

const Actions = tiwi(Row)`
  justify-end
  gap-controls
`;

//
// Component.
//

export const KeyboardPage: FC<KeyboardPageProps> = props => {
  const { layout, initialMenu, isInitiallyAsking = false } = props;
  const { value, refusal, forgetting, hasFirst, changes } = useKeyboard();
  const [isAsking, setIsAsking] = useState(isInitiallyAsking);

  if (value.kind !== "value") {
    return (
      <Section testID="settings-keyboard">
        <SectionRow label={t`Keyboard settings unavailable`} testID="settings-keyboard-status" />
      </Section>
    );
  }

  const { methods } = value.value;
  const has = (typing: string) => methods.some(method => "typing" in method && method.typing === typing);
  const addable = KNOWN.filter(typing => !has(typing));
  const isDisabled = changes === undefined;
  const isForgetting = forgetting === "pending" || forgetting === "late";
  const note = refusal?.kind === "unknown" ? t`The change could not be confirmed.`
    : refusal ? t`The change could not be saved.`
    : hasFirst && methods.length > 0 ? t`Apps that were already open may need to be opened again before you can type with a new keyboard.`
    : undefined;
  const wordsNote = forgetting === "late" ? t`We couldn’t confirm that the words were removed. If needed, the computer will try again when you next sign in.`
    : forgetting === "done" ? t`The learned words were forgotten.`
    : undefined;

  function onRowAction(method: AddedMethod, action: string) {
    if (action === "remove") {
      changes?.onRemove(method);
    } else {
      changes?.onMove(method, action === "up" ? -1 : 1);
    }
  }

  return (
    <>
      <Keyboards role="none">
        <Section title={t`Keyboards`} note={note} testID="settings-keyboards">
          <SectionRow label={layout ?? t`Your account’s layout`} detail={t`Always first. You sign in with it.`}
            testID="settings-keyboard-own" />
          {methods.map((method, at) => {
            const id = "typing" in method ? method.typing : `${method.layout}-${method.variant ?? ""}`;
            const { name, detail } = wordsOf(method);
            const entries: MenuEntry[] = [
              { value: "up", label: t`Move Up`, isDisabled: at === 0 },
              { value: "down", label: t`Move Down`, isDisabled: at === methods.length - 1 },
              { separator: true },
              { value: "remove", label: t`Remove` },
            ];
            return (
              <SectionRow key={id} label={name} detail={detail} testID={`settings-keyboard-${id}`}>
                <Menu label={t`Options for ${name}`} entries={entries} align="end" isInitiallyOpen={initialMenu === id}
                  testID={`settings-keyboard-${id}-menu`} onAction={action => onRowAction(method, action)}
                  trigger={<IconButton label={t`Options for ${name}`} icon={ellipsis} isBare isDisabled={isDisabled} />} />
              </SectionRow>
            );
          })}
        </Section>
        <Actions role="none">
          <Menu label={t`Add Keyboard`} align="end" isInitiallyOpen={initialMenu === "add"} testID="settings-keyboard-add-menu"
            entries={addable.map((typing): MenuEntry => {
              const { name, detail } = wordsOf({ typing });
              return { value: typing, label: name, detail };
            })}
            trigger={(
              <Button icon={plus} isDisabled={isDisabled || addable.length === 0} testID="settings-keyboard-add">
                <Tr>Add Keyboard</Tr>
              </Button>
            )}
            onAction={typing => changes?.onAdd(typing)} />
        </Actions>
      </Keyboards>
      {methods.length > 0 && (
        <Section testID="settings-keyboard-switching"
          note={has("korean") ? t`The 한/영 key switches too, on keyboards that have it.` : undefined}>
          <SectionRow label={t`Switch Keyboards`} value={t`Control-Space`} testID="settings-keyboard-key"
            detail={methods.length > 1 ? t`Hold Control and press Space again to go through all of them.` : undefined} />
        </Section>
      )}
      {/* Always there: who has removed Pinyin can still have its words forgotten. */}
      <Section title={t`Learned Words`} note={wordsNote} testID="settings-keyboard-words">
        <SectionRow label={t`Pinyin learns the words you choose`} detail={t`They are offered first the next time you type them.`}>
          <Button isDisabled={isDisabled || isForgetting} testID="settings-keyboard-forget" onPress={() => setIsAsking(true)}>
            {forgetting === "pending" ? <Tr>Forgetting…</Tr> : <Tr>Forget Learned Words…</Tr>}
          </Button>
        </SectionRow>
      </Section>
      {isAsking && (
        <Dialog title={t`Forget Learned Words?`} isDestructive confirmLabel={t`Forget`} testID="settings-keyboard-asking"
          description={t`Pinyin goes back to the words it came with. You can’t undo this.`}
          onCancel={() => setIsAsking(false)}
          onConfirm={() => {
            setIsAsking(false);
            changes?.onForget();
          }} />
      )}
    </>
  );
};
