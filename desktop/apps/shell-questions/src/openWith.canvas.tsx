// The Open With dialog (T2658) over a plain desktop that is dimmed, as the compositor does it. The
// dialog is the one that would ship; the files, the browser and the apps are made up, and nothing is
// opened or kept. An answer is said in words, and Ask Again brings the dialog back.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Button, Column, Preview, Row } from "@rouge-kit/components";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "@rouge-kit/components/canvas-icons";
import { Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { OpenWithApp, OpenWithAsked, OpenWithFile, OpenWithLink, OpenWithLinkApp } from "./openWith.ts";
import { OpenWithDialog } from "./openWithDialog.tsx";

//
// Constants.
//

const app = (id: string, name: string, icon: ApprovedApp): OpenWithApp => ({ id, name, icon: approvedIconFile(icon) });

const PREVIEW = app("org.example.Preview", "Preview", "Photos");
const FILE: OpenWithFile = {
  kind: "file",
  fileName: "Lease.pdf",
  fileType: "PDF Document",
  suggested: [app("org.example.Books", "Books", "Notes"), PREVIEW, app("org.example.Quill", "Quill", "Mail")],
  others: [app("org.example.Browser", "Browser", "Browser"), app("org.example.Player", "Player", "Videos")],
  defaultId: undefined,
  defaultFrom: undefined,
  isDefaultGone: false,
  isUnreadable: false,
};
const FILE_WITH_DEFAULT: OpenWithFile = { ...FILE, defaultId: PREVIEW.id, defaultFrom: "person" };

const FILE_USED_NOW: OpenWithFile = { ...FILE, defaultId: PREVIEW.id, defaultFrom: "system" };
// The chosen app is gone and one other is left: it is still asked, and nothing is chosen.
const FILE_GONE: OpenWithFile = { ...FILE, suggested: [PREVIEW], others: [], isDefaultGone: true };
const FILE_UNREADABLE: OpenWithFile = { ...FILE, isUnreadable: true };

const linkApp = (id: string, name: string | undefined, source: string, icon: ApprovedApp | undefined, canOpen = true): OpenWithLinkApp => ({
  id, name, source, icon: icon && approvedIconFile(icon), canOpen,
});

const STUDIO = linkApp("org.example.PhotoStudio", "Photo Studio", "Flathub", "Photos");
const BETA = linkApp("org.example.PhotoStudio.Beta", "Photo Studio Beta", "example.org Beta", "Videos");
const NAMELESS = linkApp("org.example.internal.SignInHelper", undefined, "example.org", undefined);
const COPY = linkApp("io.example.StudioClient", "Photo Studio", "example.io", undefined, false);
const SAME_NAME = linkApp("io.example.StudioClient", "Photo Studio", "example.io", "Videos");
const link = (apps: readonly OpenWithLinkApp[], scheme = "photostudio"): OpenWithLink => ({ kind: "link", browser: "Browser", scheme, apps });

const LONG_NAME = "The Extraordinarily Long Name of an Example Application for All";
const LONG_SOURCE = "A Very Long Source Name That Goes On for Sixty Four Characters.";
const LONG_ID = `org.example.${"averylongpartofanid.".repeat(12)}App`.slice(0, 255);
const LONG_KIND = `org.example.${"averylongkind.".repeat(18)}`.slice(0, 255);
const LONG = link([linkApp(LONG_ID, LONG_NAME, LONG_SOURCE, "Videos"), linkApp(`${LONG_ID}.Beta`, undefined, LONG_SOURCE, undefined, false)], LONG_KIND);
const TWELVE = link((["Messages", "Mail", "Notes", "Music", "Files", "Calendar", "Photos", "Videos", "Browser", "Messages", "Mail", "Notes"] as const)
  .map((icon, i) => linkApp(`org.example.App${i + 1}`, `Example ${i + 1}`, "Flathub", icon)));

//
// Props.
//

interface DeskProps {
  readonly caption: string;
  readonly asked: OpenWithAsked;
  readonly hasOpenOnce?: boolean;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-6
`;

const Desks = tiwi(Row)`
  items-start
  gap-6
`;

const Labelled = tiwi(Column)`
  gap-2
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Screen = tiwi(Column)`
  relative
  w-[480px]
  h-[660px]
  items-center
  justify-center
  rounded-[16px]
  corner-continuous
  overflow-hidden
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

const Dimmed = tiwi.view`
  absolute
  inset-0
  bg-scrim
`;

const Surface = tiwi.view`
  relative
  w-[480px]
  h-[660px]
`;

const Said = tiwi(Column)`
  items-center
  gap-3
`;

const SaidText = tiwi.text`
  text-sm
  text-white
`;

//
// Component.
//

const Desk: FC<DeskProps> = props => {
  const { caption, asked, hasOpenOnce } = props;
  const [said, setSaid] = useState<string>();

  return (
    <Labelled role="none">
      <Caption>{caption}</Caption>
      <Preview>
        <Screen role="none">
          <Fakes fakes={approvedIconFakes()}>
            {said === undefined ? (
              <>
                <Dimmed role="none" />
                <Surface role="none">
                  <OpenWithDialog
                    asked={asked}
                    hasOpenOnce={hasOpenOnce}
                    onOpen={(id, isAlways) => setSaid(isAlways ? `${id}, from now on` : `${id}, this once`)}
                    onCancel={() => setSaid("Canceled, nothing opens")}
                  />
                </Surface>
              </>
            ) : (
              <Said role="none">
                <SaidText>{said.slice(0, 60)}</SaidText>
                <Button onPress={() => setSaid(undefined)}>Ask Again</Button>
              </Said>
            )}
          </Fakes>
        </Screen>
      </Preview>
    </Labelled>
  );
};

//
// Entries.
//

const SETTINGS = { group: "Desktop/Questions", size: "content" } as const;

export const AFileAndALink = entry("Open With: a file and a link", () => (
  <Desks role="none">
    <Desk caption="A file’s apps" asked={FILE_WITH_DEFAULT} />
    <Desk caption="A link’s apps: the same rows" asked={link([STUDIO, BETA, NAMELESS])} />
    <Desk caption="Two apps of the same name show their ids" asked={link([STUDIO, SAME_NAME, BETA])} />
  </Desks>
), SETTINGS);

export const AFile = entry("Open With: a file", () => (
  <Desks role="none">
    <Desk caption="No default yet: nothing is chosen" asked={FILE} />
    <Desk caption="The person’s default comes chosen" asked={FILE_WITH_DEFAULT} />
  </Desks>
), SETTINGS);

export const AFileWhenItComesUp = entry("Open With: a file, when it comes up", () => (
  <Page role="none">
  <Desks role="none">
    <Desk caption="The chosen app is gone; one other is left" asked={FILE_GONE} />
    <Desk caption="The kept choice cannot be read (choose an app)" asked={FILE_UNREADABLE} />
  </Desks>
  <Desks role="none">
    <Desk caption="A default the person chose" asked={FILE_WITH_DEFAULT} />
    <Desk caption="An app only used at present" asked={FILE_USED_NOW} />
  </Desks>
  </Page>
), SETTINGS);

export const SeveralApps = entry("Open With: a link, several apps", () => (
  <Desks role="none">
    <Desk caption="Nothing is chosen beforehand; one has no name" asked={link([STUDIO, BETA, NAMELESS])} />
  </Desks>
), SETTINGS);

export const OneApp = entry("Open With: a link, one app", () => (
  <Desks role="none">
    <Desk caption="The first time, one app: it comes chosen, and Return does nothing" asked={link([STUDIO])} />
  </Desks>
), SETTINGS);

export const TwoOrThreeButtons = entry("Open With: a link, two or three buttons", () => (
  <Desks role="none">
    <Desk caption="1: three buttons, as for a file" asked={link([STUDIO])} hasOpenOnce />
    <Desk caption="2: Cancel and Open; a yes is kept" asked={link([STUDIO])} />
  </Desks>
), SETTINGS);

export const LongNames = entry("Open With: long names, twelve apps", () => (
  <Desks role="none">
    <Desk caption="The longest name, source, id and kind of link" asked={LONG} />
    <Desk caption="Twelve apps: the list scrolls" asked={TWELVE} />
  </Desks>
), SETTINGS);

export const CannotBeChosen = entry("Open With: one cannot be chosen", () => (
  <Desks role="none">
    <Desk caption="One of several cannot be chosen" asked={link([STUDIO, COPY, BETA])} />
    <Desk caption="The only app cannot be chosen" asked={link([COPY])} />
  </Desks>
), SETTINGS);
