// Open With: which app opens this file (T625, on the words and rules of T644's design). It comes up
// for a file whose kind has no app set, and from Open With > Other.
//
// - The suggested apps are those that say they open the kind. The others come after them and can be
//   tried once: "Always" is not offered for them.
// - Nobody chose: nothing is chosen here either, and Open waits for a press.
// - A default says whose choice it is. The person's own cannot be chosen again; the system's can be made
//   theirs, and so can an app that is the only one, which is not called a default.
// - "Always" is off at first, and off again at each choice of another app.
// - No app says it opens the kind: the way to the Store takes the place of "Always".
import { useState, type FC } from "react";
import { Button, Checkbox, Column, Dialog, Row } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { AppChoiceList } from "./appChoiceList.tsx";
import type { Asked } from "./fixture.ts";

//
// Constants.
//

/** What the dialog has beside its list, the 16 points it leaves above and below included, with a
 *  description of one line. */
const AROUND_LIST = 238;
const DESCRIPTION_LINE = 20;

//
// Props.
//

interface OpenWithChooserProps {
  readonly asked: Asked;
  /** The window it comes up in. The list gives way in a low one, so that "Always" and the buttons stay
   *  in view. Counted here; the real window needs Dialog to give a list the height that is left. */
  readonly windowHeight: number;
  /** Entries only: what is chosen as it comes up. */
  readonly initialChoice?: string;
  readonly isInitiallyAlways?: boolean;
  readonly testID: string;
  readonly onOpen: (id: string, isAlways: boolean) => void;
  readonly onFindInStore: () => void;
  readonly onCancel: () => void;
}

//
// Style.
//

const Content = tiwi(Column)`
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
  shrink
  min-w-0
  text-sm
  truncate
`;

// "Always", and why it cannot be used.
const Remember = tiwi(Column)`
  gap-1
`;

const StoreLine = tiwi(Row)`
  items-center
`;

const Why = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const OpenWithChooser: FC<OpenWithChooserProps> = props => {
  const { asked, windowHeight, initialChoice, isInitiallyAlways = false, testID, onOpen, onFindInStore, onCancel } = props;
  const { fileName, fileType, suggested, others, defaultId, defaultFrom, isDefaultGone, isUnreadable } = asked;
  const [chosen, setChosen] = useState(initialChoice ?? defaultId);
  const [isAlways, setIsAlways] = useState(isInitiallyAlways);
  const hasSuggested = suggested.length > 0;
  const hasApps = hasSuggested || others.length > 0;
  const isTheirs = chosen === defaultId && defaultFrom === "person";
  const canBeAlways = !isUnreadable && !isTheirs && suggested.some(a => a.id === chosen);

  const choose = (id: string) => {
    if (id !== chosen) {
      setChosen(id);
      setIsAlways(false);
    }
  };

  // "Always" was said of the app chosen, and goes with no other: a double press may name another row
  // before that row is drawn as the choice.
  const open = (id: string) => onOpen(id, isAlways && canBeAlways && id === chosen);

  return (
    <Dialog
      title={t`Open With`}
      description={hasSuggested
        ? isDefaultGone ? t`Your default app is unavailable. Choose another app for “${fileName}”.` : t`Choose an app for “${fileName}”.`
        : hasApps ? t`No installed app is made for “${fileName}”. You can try one, or look for another in the Store.`
        : isDefaultGone ? t`Your default app is unavailable. No other installed app can open “${fileName}”.`
        : t`No installed app can open “${fileName}”.`}
      confirmLabel={hasApps ? t`Open` : t`Find Apps in Store`}
      isConfirmDisabled={hasApps && !chosen}
      testID={testID}
      onConfirm={() => {
        if (!hasApps) {
          onFindInStore();
        } else if (chosen) {
          open(chosen);
        }
      }}
      onCancel={onCancel}
    >
      <Content role="none">
        <TypeLine role="none">
          <TypeLabel><Tr>File type</Tr></TypeLabel>
          <TypeName>{fileType}</TypeName>
        </TypeLine>
        {hasApps ? (
          <AppChoiceList
            suggested={suggested}
            others={others}
            defaultId={defaultId}
            defaultNote={defaultFrom === "onlyApp" ? "" : defaultFrom === "system" ? t.string`System default` : t.string`Default`}
            chosen={chosen}
            room={windowHeight - AROUND_LIST - (isDefaultGone || !hasSuggested ? DESCRIPTION_LINE : 0)}
            testID={`${testID}-apps`}
            onChoose={choose}
            onOpen={open}
          />
        ) : undefined}
        {hasSuggested ? (
          <Remember role="none">
            <Checkbox isChecked={isAlways && canBeAlways} isDisabled={!canBeAlways} testID={`${testID}-always`} onChange={setIsAlways}>
              {t.string`Always use this app for this file type`}
            </Checkbox>
            {isUnreadable ? <Why><Tr>Can’t read your default app settings.</Tr></Why> : undefined}
          </Remember>
        ) : hasApps ? (
          <StoreLine role="none">
            <Button testID={`${testID}-store`} onPress={onFindInStore}><Tr>Find Apps in Store</Tr></Button>
          </StoreLine>
        ) : undefined}
      </Content>
    </Dialog>
  );
};
