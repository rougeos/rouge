// One app of the Open With dialog, to choose (openWithList.tsx): its picture and its name. A file's app
// may have a word at the row's end. A link's app says under its name where it is from and its id, which
// are always seen, and there the word has a line of its own, so that it takes no room from them.
import type { FC } from "react";
import { AppIcon, Column, Row } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";

//
// Props.
//

interface OpenWithRowProps {
  /** The app's name, or its id where it has none. */
  readonly title: string;
  /** The title is the id: it keeps both its ends, and is not written twice. */
  readonly isTitleId: boolean;
  /** That the app is the default, or that it cannot be chosen. */
  readonly note: string | undefined;
  /** Where a link's app is from. A file's app says no more than its name. */
  readonly source: string | undefined;
  /** A link's app's id. */
  readonly appId: string | undefined;
  readonly icon: AppIconFile | undefined;
  readonly isChosen: boolean;
  readonly isDisabled: boolean;
  readonly testID: string;
  readonly onChoose: () => void;
  /** Two presses on the app. */
  readonly onOpen: (() => void) | undefined;
}

//
// Style.
//

const Layout = tiwi(Row)`
  shrink-0
  items-center
  gap-2
  min-h-9
  px-2
  py-1

  rounded-lg
  corner-continuous
  focus-visible:ring-2
  ring-focus-ring
  ring-inset

  ${{
    chosen: `
      bg-fill-3
      inactive:bg-fill-2
    `,
  }}
`;

// An app that cannot be chosen is faded; that it cannot is not.
const Picture = tiwi.view`
  shrink-0

  ${{
    disabled: "opacity-disabled",
  }}
`;

const Lines = tiwi(Column)`
  flex-1
  min-w-0
`;

const NameLine = tiwi(Row)`
  items-center
  gap-2
`;

const Name = tiwi.text`
  flex-1
  min-w-0
  text-sm
  truncate-fade

  ${{
    disabled: "opacity-disabled",
    middle: "truncate-middle",
  }}
`;

const Note = tiwi.text`
  shrink-0
  text-xs
  text-secondary
`;

// Read whole: a long one takes a second line.
const Source = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

const Reason = tiwi.text`
  text-[12px]
  leading-[16px]
  text-primary
  whitespace-normal
`;

// An id keeps both its ends: the middle is what is cut.
const Id = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  truncate-middle
`;

//
// Component.
//

export const OpenWithRow: FC<OpenWithRowProps> = props => {
  const { title, isTitleId, note, source, appId, icon, isChosen, isDisabled, testID, onChoose, onOpen } = props;
  const heard = [
    ...(note === undefined ? [] : [note]),
    ...(source === undefined ? [] : [t.string`From ${source}.`]),
    ...(appId === undefined ? [] : [t.string`Its ID is ${appId}.`]),
  ];

  return (
    <Layout
      role="radio"
      aria-label={title}
      aria-description={heard.length > 0 ? heard.join(" ") : undefined}
      aria-checked={isChosen}
      disabled={isDisabled}
      focusable={!isDisabled}
      $chosen={isChosen}
      testID={testID}
      onPress={isDisabled ? undefined : (e?: { readonly count: number }) => (e?.count === 2 && onOpen ? onOpen() : onChoose())}
    >
      <Picture role="none" $disabled={isDisabled}><AppIcon icon={icon} size={source === undefined ? 24 : 32} /></Picture>
      <Lines role="none">
        <NameLine role="none">
          <Name $disabled={isDisabled} $middle={isTitleId}>{title}</Name>
          {note === undefined || source !== undefined ? undefined : <Note>{note}</Note>}
        </NameLine>
        {source === undefined ? undefined : <Source><Tr>From {source}</Tr></Source>}
        {appId === undefined || isTitleId ? undefined : <Id>{appId}</Id>}
        {note === undefined || source === undefined ? undefined : <Reason>{note}</Reason>}
      </Lines>
    </Layout>
  );
};
