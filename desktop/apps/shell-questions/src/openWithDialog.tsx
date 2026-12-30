// Open With: which app opens this file, or this link of a web page into an app. One dialog for both,
// owned by the desktop (T2658; the list and the buttons are those approved for Files in T644). The
// frame, the list, the rows and the buttons are shared; the words and what a row says differ.
//
// A file: the person asked, so Return presses Open Once, and two presses on an app open it once. Only
// Always Open changes the default.
//
// A link: it comes by itself, over what the person was typing into a web page. So nothing is Return's,
// the keyboard rests on the buttons, and a press counts only once the dialog has been in sight. Every
// app's source and id are read. Of several apps none is chosen beforehand; one app alone is.
import { useState, type FC } from "react";
import { Column, Dialog, Row } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { OpenWithAsked } from "./openWith.ts";
import { OpenWithList } from "./openWithList.tsx";
import { plain } from "./plainText.ts";

//
// Props.
//

interface OpenWithDialogProps {
  readonly asked: OpenWithAsked;
  /** For the design round, while the owner chooses the buttons of a link: the three of a file, in
   *  place of Cancel and Open, where a yes is kept. */
  readonly hasOpenOnce?: boolean;
  /** `isAlways`: the app is kept for the kind of file or link. */
  readonly onOpen: (id: string, isAlways: boolean) => void;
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
  shrink-0
  text-sm
  text-secondary
`;

const TypeName = tiwi.text`
  flex-1
  min-w-0
  text-sm
  truncate-middle
`;

const Why = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const OpenWithDialog: FC<OpenWithDialogProps> = props => {
  const { asked, hasOpenOnce, onOpen, onCancel } = props;
  const isLink = asked.kind === "link";
  const [chosen, setChosen] = useState(() => asked.kind === "file" ? asked.defaultId
    : asked.apps.length === 1 && asked.apps[0]!.canOpen ? asked.apps[0]!.id : undefined);
  const isKeptByOpen = isLink && !hasOpenOnce;
  const isSuggested = asked.kind === "link" || asked.suggested.some(app => app.id === chosen);
  const isTheirs = asked.kind === "file" && chosen === asked.defaultId && asked.defaultFrom === "person";
  const isUnreadable = asked.kind === "file" && asked.isUnreadable;
  const canBeAlways = chosen !== undefined && isSuggested && !isTheirs && !isUnreadable;
  const isOnlyApp = asked.kind === "link" && asked.apps.length === 1;

  let description;
  let why;
  if (asked.kind === "file") {
    const fileName = plain(asked.fileName);
    description = asked.suggested.length > 0
      ? asked.isDefaultGone ? t`Your default app is unavailable. Choose another app for “${fileName}”.` : t`Choose an app for “${fileName}”.`
      : asked.isDefaultGone ? t`Your default app for “${fileName}” is unavailable. No other app lists this file type.`
      : t`No installed app lists this file type. One may still open “${fileName}”.`;
    why = isUnreadable ? t`Can’t read your default app settings, so Always Open is off.`
      : asked.suggested.length === 0 ? undefined
      : isTheirs ? t`This is already your default app for this file type.`
      : chosen !== undefined && !isSuggested ? t`This app may not open this file type.`
      : t`Always Open sets the default app for this file type.`;
  } else {
    const browser = plain(asked.browser);
    description = isOnlyApp ? t`${browser} wants to open this app.` : t`${browser} wants to open an app. Choose which one.`;
    why = !asked.apps.some(app => app.canOpen) ? undefined
      : isKeptByOpen ? t`From now on, this type of link opens in the chosen app without asking.`
      : t`Always Open uses the chosen app for this type of link from now on, without asking.`;
  }

  return (
    <Dialog
      title={isOnlyApp ? t`Open App?` : t`Open With`}
      description={description}
      confirmLabel={isKeptByOpen ? t`Open` : t`Open Once`}
      alternate={isKeptByOpen ? undefined : { label: t`Always Open`, isDisabled: !canBeAlways, onPress: () => canBeAlways && onOpen(chosen, true) }}
      isConfirmDisabled={chosen === undefined}
      shouldFocusButtons={isLink}
      hasNoDefaultButton={isLink}
      isUnasked={isLink}
      hasOwnSurface
      testID="open-with"
      onConfirm={() => chosen !== undefined && onOpen(chosen, isKeptByOpen)}
      onCancel={onCancel}
    >
      <Content role="none">
        <TypeLine role="none">
          <TypeLabel>{asked.kind === "file" ? <Tr>File type</Tr> : <Tr>Link type</Tr>}</TypeLabel>
          <TypeName>{asked.kind === "file" ? plain(asked.fileType) : plain(`${asked.scheme}:`)}</TypeName>
        </TypeLine>
        <OpenWithList asked={asked} chosen={chosen} onChoose={setChosen} onOpen={id => onOpen(id, false)} />
        {why === undefined ? undefined : <Why>{why}</Why>}
      </Content>
    </Dialog>
  );
};
