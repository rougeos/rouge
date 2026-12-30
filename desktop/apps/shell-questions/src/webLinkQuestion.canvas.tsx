// The question that opens an app from a web page (T2658), over a plain desktop that is dimmed, as the
// dialog's surface does it. The dialog is the one that ships, in a surface of the size that the question of
// memory has; the browser and the apps are made up, and nothing is opened or kept.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Button, Column, Preview } from "@rouge-kit/components";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "@rouge-kit/components/canvas-icons";
import { Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { LinkApp } from "./linkApps.ts";
import { LinkQuestionDialog } from "./linkQuestionDialog.tsx";

//
// Constants.
//

const app = (name: string | undefined, id: string, source: string, icon: ApprovedApp | undefined, canOpen = true): LinkApp => ({
  id, name, source, icon: icon && approvedIconFile(icon), canOpen,
});

const EXAMPLE = app("Example", "org.example.App", "Flathub", "Messages");
const THREE: readonly LinkApp[] = [
  EXAMPLE,
  app("Example Chat for Teams, Classrooms and Communities", "com.example.teams.Chat", "Flathub", "Mail"),
  app("Example Beta", "org.example.App.Beta", "example.org Beta", "Notes"),
];
const NO_NAME: readonly LinkApp[] = [app(undefined, "org.example.internal.SignInHelper", "example.org", undefined)];
const ONE_REFUSED: readonly LinkApp[] = [
  EXAMPLE,
  app("Example", "io.example.ExampleClient", "example.io", undefined, false),
  app("Example Beta", "org.example.App.Beta", "example.org Beta", "Notes"),
];
const ONLY_REFUSED: readonly LinkApp[] = [ONE_REFUSED[1]!];
const LONG_NAME = "The Extraordinarily Long Name of an Example Application for All";
const LONG_SOURCE = "A Very Long Source Name That Goes On for Sixty Four Characters.";
const LONG_ID = `org.example.${"averylongpartofanid.".repeat(12)}App`.slice(0, 255);
const LONG_KIND = `org.example.${"averylongkind.".repeat(18)}`.slice(0, 255);
const LONG: readonly LinkApp[] = [app(LONG_NAME, LONG_ID, LONG_SOURCE, "Videos")];
const MANY: readonly LinkApp[] = (["Messages", "Mail", "Notes", "Music", "Files", "Calendar", "Photos", "Videos", "Browser", "Messages", "Mail", "Notes"] as const)
  .map((icon, i) => app(`Example ${i + 1}`, `org.example.App${i + 1}`, "Flathub", icon));

//
// Props.
//

interface DeskProps {
  readonly apps: readonly LinkApp[];
  readonly kind?: string;
  readonly isNoteAtFoot?: boolean;
}

//
// Style.
//

const Screen = tiwi(Column)`
  relative
  w-[800px]
  h-[640px]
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
  w-[672px]
  h-[640px]
`;

//
// Component.
//

const Desk: FC<DeskProps> = props => {
  const { apps, kind, isNoteAtFoot } = props;
  const [isAsking, setIsAsking] = useState(true);
  const end = () => setIsAsking(false);

  return (
    <Preview>
      <Screen role="none">
        <Fakes fakes={approvedIconFakes()}>
          {isAsking ? (
            <>
              <Dimmed role="none" />
              <Surface role="none">
                <LinkQuestionDialog browser="Browser" kind={kind ?? "example"} apps={apps} isNoteAtFoot={isNoteAtFoot} isKept onOpen={end} onCancel={end} />
              </Surface>
            </>
          ) : <Button onPress={() => setIsAsking(true)}>Ask Again</Button>}
        </Fakes>
      </Screen>
    </Preview>
  );
};

//
// Entries.
//

const SETTINGS = { group: "Desktop/Questions", size: "content" } as const;

export const OneAppA = entry("Link question A: said under the title", () => <Desk apps={[EXAMPLE]} />, SETTINGS);
export const OneAppB = entry("Link question B: a line at the foot", () => <Desk apps={[EXAMPLE]} isNoteAtFoot />, SETTINGS);
export const ThreeApps = entry("Link question: three apps", () => <Desk apps={THREE} />, SETTINGS);
export const NoName = entry("Link question: an app with no name", () => <Desk apps={NO_NAME} />, SETTINGS);
export const OneRefused = entry("Link question: one cannot be chosen", () => <Desk apps={ONE_REFUSED} />, SETTINGS);
export const OnlyRefused = entry("Link question: the only app cannot be chosen", () => <Desk apps={ONLY_REFUSED} />, SETTINGS);
export const LongEverything = entry("Link question: long everything", () => <Desk apps={LONG} kind={LONG_KIND} />, SETTINGS);
export const ManyApps = entry("Link question: twelve apps", () => <Desk apps={MANY} />, SETTINGS);
