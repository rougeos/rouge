// The question that opens an app from a web page (T2658; desktop/portal/docs/app-links.md): with one
// app "Open NAME?", with more which of them, none chosen beforehand. A yes is remembered for that
// kind of link. It is the library's Dialog, so Escape and Cancel answer no, and as it comes by itself
// a press that was on its way elsewhere answers nothing. Return answers only once an app of several
// has been chosen: a yes is remembered, and the link can hold a sign-in.
import { useState, type FC } from "react";
import { AppIcon, Column, Dialog, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { LinkAppNames } from "./linkAppNames.tsx";
import { LinkAppRow } from "./linkAppRow.tsx";
import { heardOf, type LinkApp } from "./linkApps.ts";
import { plain, quoted } from "./plainText.ts";

//
// Constants.
//

// A kind of link can be 255 characters: it is shortened in its middle before it goes into a sentence.
const KIND_START = 20;
const KIND_END = 10;

//
// Props.
//

interface LinkQuestionDialogProps {
  /** The name of the browser that asks. */
  readonly browser: string;
  /** The kind of link, without its colon. */
  readonly kind: string;
  /** Every app that declares the kind; one or more. */
  readonly apps: readonly LinkApp[];
  /** For the design round, while the owner chooses between two proposals: what is remembered is said
   *  in a line at the foot, not under the title. */
  readonly isNoteAtFoot?: boolean;
  /** A yes will be remembered: where not, nothing says that it will. */
  readonly isKept: boolean;
  /** The place in `apps` of the one that was chosen. */
  readonly onOpen: (index: number) => void;
  readonly onCancel: () => void;
}

//
// Style.
//

const Identity = tiwi(Row)`
  items-center
  gap-3
`;

// The list's ground stays whole, and the rows scroll and fade inside it: it is seen to end, with the
// Dialog's own gap below. Its height leaves room for a title and a sentence of three lines; in a
// lower window the Dialog's middle scrolls too.
const Apps = tiwi(Column)`
  overflow-hidden
  rounded-lg
  corner-continuous
  bg-fill-1
`;

const Rows = tiwi.scroll`
  flex
  flex-col
  max-h-72
  p-1
  gap-0.5
  scroll-fade
  scroll-fade-min-0
`;

// The sentence under the title, in the look of the Dialog's own description but with its lines filled:
// the description makes them equally long, and so ends them early.
const Said = tiwi.text`
  text-xs
  leading-[19px]
  text-secondary
  whitespace-normal
`;

const Note = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const LinkQuestionDialog: FC<LinkQuestionDialogProps> = props => {
  const { browser, kind, apps, isNoteAtFoot, isKept, onOpen, onCancel } = props;
  const [chosen, setChosen] = useState<string>();
  const only = apps.length === 1 ? apps[0] : undefined;
  const index = only ? (only.canOpen ? 0 : -1) : apps.findIndex(app => app.id === chosen && app.canOpen);
  const asker = plain(browser);
  const linkKind = quoted(kind.length > KIND_START + KIND_END + 2 ? `${kind.slice(0, KIND_START)}…${kind.slice(-KIND_END)}` : kind).replaceAll(".", ".\u200b");
  const appName = only ? plain(only.name ?? only.id) : "";
  const title = only ? t`Open ${appName}?` : t`Open Which App?`;
  const underTitle = only
    ? t`${asker} wants to open this app. If you open it, “${linkKind}” links will open it from now on without asking.`
    : t`${asker} wants to open an app. The one you choose will open “${linkKind}” links from now on.`;
  const atFoot = t`Asked by ${asker}. If you open it, it’s remembered for “${linkKind}” links.`;
  // For who hears it: the sentence and each app with its source and its id. A screen reader says of a
  // dialog only its name and the longer texts in it, and an id is one word.
  const spoken = [...(isKept ? [isNoteAtFoot ? atFoot : underTitle] : []), ...apps.map(app => [`${plain(app.name ?? app.id)}.`, ...heardOf(app)].join(" "))].map(String);

  return (
    <Dialog title={title} confirmLabel={t`Open`} isConfirmDisabled={index < 0}
      shouldFocusButtons spokenLines={spoken} hasNoDefaultButton={only !== undefined || index < 0} isUnasked hasOwnSurface testID="link-question" onConfirm={() => onOpen(index)} onCancel={onCancel}>
      {isNoteAtFoot || !isKept ? undefined : <Said>{underTitle}</Said>}
      {only ? (
        <Identity role="none">
          <AppIcon icon={only.icon} size={48} />
          <LinkAppNames app={only} />
        </Identity>
      ) : (
        <Apps role="group" aria-label={t`Apps`}>
          <Rows role="none" focusGroup>
            {apps.map((app, i) => <LinkAppRow key={app.id} app={app} isChosen={i === index} onChoose={() => setChosen(app.id)} />)}
          </Rows>
        </Apps>
      )}
      {isNoteAtFoot && isKept ? <Note>{atFoot}</Note> : undefined}
    </Dialog>
  );
};
