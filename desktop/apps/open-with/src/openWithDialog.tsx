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
import { useMemo, useState, type FC } from "react";
import { Column, Dialog, List, Row, type ListItem, type ListSection } from "@rouge-kit/components";
import { plural, t, Tr, useLocale } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { alikeNames } from "./alikeNames.ts";
import type { OpenWithApp, OpenWithAsked, OpenWithLinkApp } from "./openWith.ts";
import { asker, plain } from "./plainText.ts";

//
// Props.
//

interface OpenWithDialogProps {
  readonly asked: OpenWithAsked;
  /** For the design round, while the owner chooses the buttons of a link: the three of a file, in
   *  place of Cancel and Open, where a yes is kept. */
  readonly hasOpenOnce?: boolean;
  /** It is drawn in the window of the app that asks, and dims it. Elsewhere it is alone on a surface
   *  of the desktop's. */
  readonly isInWindow?: boolean;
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
  const { asked, hasOpenOnce, isInWindow, onOpen, onCancel } = props;
  // (The list's words are plain text, made again when the person changes the language.)
  const { language } = useLocale();
  const isLink = asked.kind === "link";
  const [chosen, setChosen] = useState(() => asked.kind === "file" ? asked.defaultId
    : asked.apps.length === 1 && asked.apps[0]!.canOpen ? asked.apps[0]!.id : undefined);
  const [chosenAtOpen] = useState(chosen);
  const isKeptByOpen = isLink && !hasOpenOnce;
  const isSuggested = asked.kind === "link" || asked.suggested.some(app => app.id === chosen);
  const isTheirs = asked.kind === "file" && chosen === asked.defaultId && asked.defaultFrom === "person";
  const isUnreadable = asked.kind === "file" && asked.isUnreadable;
  const canBeAlways = chosen !== undefined && isSuggested && !isTheirs && !isUnreadable;
  const isOnlyApp = asked.kind === "link" && asked.apps.length === 1;

  // The list's apps: a file's suggested ones under their heading and the others under theirs; all of
  // a link's apps declare its kind, and are the suggested ones.
  const sections: readonly ListSection[] = useMemo(() => {
    const apps: readonly OpenWithApp[] = asked.kind === "link" ? asked.apps : [...asked.suggested, ...asked.others];
    // The apps whose names look like another's, or are of two alphabets: their rows say their ids.
    // Unseen characters and extra spaces are gone already (`asker`).
    const isAlike = alikeNames(apps.map(app => asker(app.name, app.id).name));
    const item = (app: OpenWithApp): ListItem => {
      const said = asker(app.name, app.id);
      // What the person chose is told apart from what is merely used at present.
      const mark = asked.kind !== "file" || app.id !== asked.defaultId ? ""
        : asked.defaultFrom === "person" ? t.string`Your default` : t.string`Used now`;
      const link = asked.kind === "link" ? app as OpenWithLinkApp : undefined;
      const source = link ? plain(link.source) : "";
      const appId = plain(app.id);
      const isTitleId = said.isId || app.name === app.id;
      const isAccessoryId = !isTitleId && isAlike[apps.indexOf(app)] === true;
      const isRefused = link !== undefined && !link.canOpen;
      const title = isTitleId ? appId : said.name;
      return {
        id: app.id,
        title,
        app: { icon: app.icon },
        titleCut: isTitleId ? "middle" : "end",
        accessory: isAccessoryId ? appId : mark,
        accessoryCut: isAccessoryId ? "middle" : "end",
        isDisabled: isRefused,
        // Where a link's app is from and its id are heard, and not written.
        spoken: [
          title,
          mark,
          link ? t.string`From ${source}` : "",
          !isTitleId && (link || isAccessoryId) ? t.string`Its ID is ${appId}.` : "",
          isRefused ? t.string`Can’t be opened from a link.` : "",
        ].filter(word => word !== "").join(", "),
      };
    };
    const [suggested, others] = asked.kind === "link" ? [asked.apps, []] : [asked.suggested, asked.others];
    return [
      { id: "suggested", title: t.string`Suggested`, items: suggested.map(item) },
      { id: "others", title: t.string`Other Apps`, note: t.string`File type not listed`, items: others.map(item) },
    ];
  }, [asked, language]);

  let description;
  let why;
  if (asked.kind === "file") {
    const fileName = plain(asked.fileName);
    description = asked.fileCount > 1 ? t`Choose an app for ${plural(asked.fileCount, { one: "# file", other: "# files" })}.`
      : asked.suggested.length > 0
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
    why = !asked.isKept || !asked.apps.some(app => app.canOpen) ? undefined
      : isKeptByOpen ? t`From now on, this type of link opens in the chosen app without asking.`
      : t`Always Open uses the chosen app for this type of link from now on, without asking.`;
  }

  return (
    <Dialog
      title={t`Open With`}
      description={description}
      confirmLabel={isKeptByOpen ? t`Open` : t`Open Once`}
      alternate={isKeptByOpen ? undefined : { label: t`Always Open`, isDisabled: !canBeAlways, onPress: () => canBeAlways && onOpen(chosen, true) }}
      isConfirmDisabled={chosen === undefined}
      shouldFocusButtons={isLink}
      hasNoDefaultButton={isLink}
      isUnasked={isLink}
      hasOwnSurface={!isInWindow}
      testID="open-with"
      onConfirm={() => chosen !== undefined && onOpen(chosen, isKeptByOpen)}
      onCancel={onCancel}
    >
      <Content role="none">
        <TypeLine role="none">
          <TypeLabel>{asked.kind === "file" ? <Tr>File type</Tr> : <Tr>Link type</Tr>}</TypeLabel>
          <TypeName>{asked.kind === "file" ? plain(asked.fileType) : plain(`${asked.scheme}:`)}</TypeName>
        </TypeLine>
        <List
          variant="framed"
          label={t`Apps`}
          sections={sections}
          selected={chosen === undefined ? [] : [chosen]}
          // What comes chosen, a default that may be far down, is in view as the dialog comes.
          reveal={chosenAtOpen}
          shouldAutoFocus={!isLink}
          testID="open-with-apps"
          rowTestID="open-with"
          // A press with Command would take the choice away: it stays.
          onSelectionChange={([id]) => id !== undefined && setChosen(id)}
          // A press on a link's app only chooses it.
          onOpen={isLink ? undefined : ([id]) => onOpen(id!, false)}
        />
        {why === undefined ? undefined : <Why>{why}</Why>}
      </Content>
    </Dialog>
  );
};
