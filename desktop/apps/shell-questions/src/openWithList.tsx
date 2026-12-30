// The apps of the Open With dialog, one to choose (openWithDialog.tsx): a file's suggested ones under
// their heading and the others under theirs, or the apps that declare a kind of link. Up and Down move
// the choice.
import type { FC } from "react";
import { Column, Row } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { OpenWithApp, OpenWithAsked } from "./openWith.ts";
import { OpenWithRow } from "./openWithRow.tsx";
import { asker, plain } from "./plainText.ts";

//
// Props.
//

interface OpenWithListProps {
  readonly asked: OpenWithAsked;
  readonly chosen: string | undefined;
  readonly onChoose: (id: string) => void;
  /** Two presses on an app of a file. A press on a link's app only chooses it. */
  readonly onOpen: (id: string) => void;
}

//
// Style.
//

// The frame stays whole, and the rows scroll and fade inside it.
const Frame = tiwi(Column)`
  shrink-0
  overflow-hidden
  rounded-xl
  corner-continuous
  border-hairline
  border-line-1
  bg-fill-1
`;

const Rows = tiwi.scroll`
  flex
  flex-col
  max-h-[268px]
  p-1
  scroll-fade
  scroll-fade-min-0
`;

const Heading = tiwi(Row)`
  shrink-0
  items-end
  h-7
  px-2
  pb-1
  gap-2
`;

const HeadingTitle = tiwi.text`
  flex-1
  min-w-0
  text-xs
  font-semibold
  text-secondary
  truncate-fade
`;

const HeadingNote = tiwi.text`
  shrink-0
  text-xs
  text-secondary
`;

//
// Component.
//

export const OpenWithList: FC<OpenWithListProps> = props => {
  const { asked, chosen, onChoose, onOpen } = props;
  const fileRow = (app: OpenWithApp) => {
    const said = asker(app.name, app.id);
    // What the person chose is told apart from what is merely used at present.
    const mark = asked.kind !== "file" || app.id !== asked.defaultId ? undefined
      : asked.defaultFrom === "person" ? t.string`Your default` : t.string`Used now`;
    return (
      <OpenWithRow
        key={app.id}
        title={said.name}
        isTitleId={said.isId}
        note={mark}
        source={undefined}
        appId={undefined}
        icon={app.icon}
        isChosen={app.id === chosen}
        isDisabled={false}
        testID={`open-with-${app.id}`}
        onChoose={() => onChoose(app.id)}
        onOpen={() => onOpen(app.id)}
      />
    );
  };

  return (
    <Frame role="none">
      <Rows role="radiogroup" aria-label={t`Apps`} focusGroup focusFollows>
        {asked.kind === "file" ? (
          <>
            {asked.suggested.length > 0 ? <Heading role="none"><HeadingTitle><Tr>Suggested</Tr></HeadingTitle></Heading> : undefined}
            {asked.suggested.map(fileRow)}
            {asked.others.length > 0 ? (
              <Heading role="none">
                <HeadingTitle><Tr>Other Apps</Tr></HeadingTitle>
                <HeadingNote><Tr>File type not listed</Tr></HeadingNote>
              </Heading>
            ) : undefined}
            {asked.others.map(fileRow)}
          </>
        ) : asked.apps.map(app => {
          const said = asker(app.name, app.id);
          return (
            <OpenWithRow
              key={app.id}
              title={said.name}
              isTitleId={said.isId}
              note={app.canOpen ? undefined : t.string`Can’t be opened from a link.`}
              source={plain(app.source)}
              appId={plain(app.id)}
              icon={app.icon}
              isChosen={app.id === chosen}
              isDisabled={!app.canOpen}
              testID={`open-with-${app.id}`}
              onChoose={() => onChoose(app.id)}
              onOpen={undefined}
            />
          );
        })}
      </Rows>
    </Frame>
  );
};
