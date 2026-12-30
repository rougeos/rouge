import { useState, type FC } from "react";
import {
  Button, Column, Dialog, IconButton, Menu, Row, Section, SectionRow, Select, type MenuEntry,
} from "@rouge-kit/components";
import { ellipsis, plus } from "@rouge-kit/icons";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { isolated, layoutName, type Accounts, type AddedMethod, type keyboard, type KeyboardLayout } from "@rouge-kit/system";
import { AddLayoutDialog } from "./addLayoutDialog.tsx";
import { useHeldLetter, type HeldLetter } from "./useHeldLetter.ts";
import { MAX_METHODS, TYPING_METHODS, useKeyboard } from "./useKeyboard.ts";
import { useKeyboardLayouts } from "./useKeyboardLayouts.ts";

//
// Constants.
//

const LAYOUT = "layout";

//
// Functions.
//

/** `layouts`: those of the system. Undefined is not known. */
function wordsOf(method: AddedMethod, layouts?: readonly KeyboardLayout[]): { readonly name: Text; readonly detail?: Text } {
  if ("typing" in method && method.typing === "korean") {
    return { name: t`Korean` };
  }
  if ("typing" in method && method.typing === "pinyin") {
    return { name: t`Pinyin`, detail: t`Chinese, Simplified` };
  }
  if ("typing" in method) {
    return { name: isolated(method.typing), detail: t`Not available on this computer` };
  }
  const { layout, variant = "" } = method;
  const name = layouts && layoutName(layouts, { layout, variant });
  return name ? { name } : { name: isolated(variant ? `${layout} (${variant})` : layout), detail: layouts && t`Not available on this computer` };
}

//
// Props.
//

export interface KeyboardPageProps {
  readonly accounts: Accounts;
  readonly keyboardSettings: typeof keyboard.settings;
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
  const { accounts, keyboardSettings } = props;
  const { value, refusal, forgetRefusal, forgetting, hasFirst, changes, onCancelForget, onConfirmForget } = useKeyboard(keyboardSettings);
  const { own, layouts, available } = useKeyboardLayouts(accounts, value.kind === "value" ? value.value.methods : undefined);
  const heldLetter = useHeldLetter();
  const [isAddingLayout, setIsAddingLayout] = useState(false);

  if (value.kind !== "value") {
    return (
      <Section testID="settings-keyboard">
        <SectionRow label={value.kind === "unknown" ? t`Keyboard settings unknown` : t`Keyboard settings unavailable`} testID="settings-keyboard-status" />
      </Section>
    );
  }

  const { methods } = value.value;
  const has = (typing: string) => methods.some(method => "typing" in method && method.typing === typing);
  const addable = TYPING_METHODS.filter(typing => !has(typing));
  const ownName = own && layouts && layoutName(layouts, own);
  const isDisabled = changes === undefined;
  const canAdd = !isDisabled && methods.length < MAX_METHODS;
  const hasLayouts = available !== undefined && available.length > 0;
  const note = refusal?.kind === "unknown" ? t`The change could not be confirmed.`
    : refusal ? t`The change could not be saved.`
    : hasFirst ? t`Apps that were already open may need to be opened again before you can type with a new keyboard.`
    : undefined;
  const wordsNote = forgetRefusal?.kind === "unknown" || forgetting === "late" ? t`We couldn’t confirm that the words were removed.`
    : forgetRefusal ? t`The request to forget learned words could not be saved.`
    : forgetting === "done" ? t`The learned words were forgotten.`
    : undefined;

  function onRowAction(method: AddedMethod, action: string) {
    if (action === "remove") {
      changes?.onRemove(method);
    } else if (action === "up" || action === "down") {
      changes?.onMove(method, action === "up" ? -1 : 1);
    }
  }

  return (
    <>
      <Keyboards role="none">
        <Section title={t`Keyboards`} note={note} isStatus testID="settings-keyboards">
          <SectionRow label={ownName ?? t`Your account’s layout`} detail={t`Always first. The locked screen begins with it.`}
            testID="settings-keyboard-own" />
          {methods.map((method, at) => {
            const id = "typing" in method ? method.typing : `${method.layout}-${method.variant ?? ""}`;
            const { name, detail } = wordsOf(method, layouts);
            const entries: MenuEntry[] = [
              { value: "up", label: t`Move Up`, isDisabled: at === 0 },
              { value: "down", label: t`Move Down`, isDisabled: at === methods.length - 1 },
              { separator: true },
              { value: "remove", label: t`Remove` },
            ];
            return (
              <SectionRow key={id} label={name} detail={detail} testID={`settings-keyboard-${id}`}>
                <Menu label={t`Options for ${name}`} entries={entries} align="end"
                  testID={`settings-keyboard-${id}-menu`} onAction={action => onRowAction(method, action)}
                  trigger={<IconButton label={t`Options for ${name}`} icon={ellipsis} isBare isDisabled={isDisabled} />} />
              </SectionRow>
            );
          })}
        </Section>
        <Actions role="none">
          <Menu label={t`Add Keyboard`} align="end" testID="settings-keyboard-add-menu"
            entries={[
              ...addable.map((typing): MenuEntry => {
                const { name, detail } = wordsOf({ typing });
                return { value: typing, label: name, detail };
              }),
              ...(addable.length > 0 ? [{ separator: true } satisfies MenuEntry] : []),
              { value: LAYOUT, label: t`Keyboard Layout…`, isDisabled: !hasLayouts },
            ]}
            trigger={(
              <Button icon={plus} isDisabled={!canAdd || (!hasLayouts && addable.length === 0)} testID="settings-keyboard-add">
                <Tr>Add Keyboard</Tr>
              </Button>
            )}
            onAction={typing => typing === LAYOUT ? setIsAddingLayout(true) : changes?.onAdd({ typing })} />
        </Actions>
      </Keyboards>
      {methods.length > 0 && (
        <Section testID="settings-keyboard-switching"
          note={has("korean") ? t`The 한/영 key switches too, on keyboards that have it.` : undefined}>
          <SectionRow label={t`Switch Keyboards`} value={t`Control-Space`} testID="settings-keyboard-key"
            detail={methods.length > 1 ? t`Hold Control and press Space again to go through all of them.` : undefined} />
        </Section>
      )}
      {heldLetter.value !== undefined && (
        <Section testID="settings-keyboard-held">
          <SectionRow label={t`Hold a Letter To`} detail={t`Terminals, games and password fields always repeat.`} isLabelOfControl>
            <Select label={t`Hold a Letter To`} size="small" value={heldLetter.value} testID="settings-keyboard-held-select"
              options={[{ value: "accents", label: t`Choose an Accent` }, { value: "repeat", label: t`Repeat the Letter` }]}
              onChange={value => heldLetter.onChange(value as HeldLetter)} />
          </SectionRow>
        </Section>
      )}
      {/* Always there: who has removed Pinyin can still have its words forgotten. */}
      <Section title={t`Learned Words`} note={wordsNote} isStatus testID="settings-keyboard-words">
        <SectionRow label={t`Pinyin learns the words you choose`} detail={t`They are offered first the next time you type them.`}>
          <Button isDisabled={!changes?.onAskForget} testID="settings-keyboard-forget" onPress={changes?.onAskForget}>
            {forgetting === "pending" ? <Tr>Forgetting…</Tr> : <Tr>Forget Learned Words…</Tr>}
          </Button>
        </SectionRow>
      </Section>
      {isAddingLayout && available && canAdd && (
        <AddLayoutDialog layouts={available}
          onCancel={() => setIsAddingLayout(false)}
          onAdd={({ layout, variant }) => {
            setIsAddingLayout(false);
            changes?.onAdd(variant ? { layout, variant } : { layout });
          }} />
      )}
      {onConfirmForget && (
        <Dialog title={t`Forget Learned Words?`} isDestructive confirmLabel={t`Forget`} testID="settings-keyboard-asking"
          description={t`Pinyin goes back to the words it came with. You can’t undo this.`}
          onCancel={onCancelForget} onConfirm={onConfirmForget} />
      )}
    </>
  );
};
