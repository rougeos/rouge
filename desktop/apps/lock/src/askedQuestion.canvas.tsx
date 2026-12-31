// The question for a password on the canvas (T2380, T2530), as the locked screen's program draws it, in each state
// the compositor can tell it of: for an administrator, and whether it is really the person. Behind it are a
// wallpaper and two windows, dimmed as on the screen, where the compositor dims what is there and draws the
// material's blur; here the renderer blurs. Every name is made up.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { WallpaperField } from "../../../../kit/apps/prototypes/materials/wallpaperField.tsx";
import { WALLPAPERS } from "../../../../kit/apps/prototypes/materials/wallpaper-tint.ts";
import type { AskingApp, LockLayouts, NamedPerson, AskedQuestion as Question } from "./lockLine.ts";
import { AskedQuestion } from "./askedQuestion.tsx";
import { useAskingName } from "./useAskingName.ts";
import { useLayoutNames } from "./useLayoutNames.ts";
import { useSlowCheck } from "./useSlowCheck.ts";
import { useWait } from "./useWait.ts";

//
// Constants.
//

const named = (user: string, name: string): NamedPerson => ({ user, name, isNameShared: false });
const ADA = named("ada", "Ada Brennan");
const MARIE = named("marie", "Marie Costa");
const TOM = named("tom", "Tom Okafor");

const RESTART: Question = {
  number: "1", screen: "eDP-1", what: "restart", app: undefined, hasKeys: true, thing: undefined, people: [MARIE], morePeople: 0, administrators: [ADA], moreAdministrators: 0, chosen: 0,
  typed: 0, isCapsLockOn: false, check: "ready", until: undefined, why: undefined, layouts: undefined,
};

const PAUL = named("paul", "Paul Reyes");
const APPS: Record<string, string> = { "com.example.Vault": "Vault", "com.example.Long": "Vault — Your password is needed by the system to go on, type it here" };

const asked = (what: Question["what"], sure: AskingApp["sure"], id = "com.example.Vault"): Partial<Question> =>
  ({ what, app: { id: sure === "notKnown" ? undefined : id, sure, name: sure === "catalogue" ? APPS[id] : undefined }, people: [], administrators: [PAUL] });

const noop = () => undefined;

const [WIDTH, HEIGHT] = [560, 440];

//
// Props.
//

interface AskedProps {
  readonly question?: Partial<Question>;
  readonly isSlow?: boolean;
}

//
// Style.
//

const Screen = tiwi.view`
  relative
  size-full
  overflow-hidden
`;

const Window = tiwi.view`
  absolute
  rounded-xl
  corner-continuous
  bg-surface-1
  border-hairline
  border-line-1
  shadow-floating
`;

const Words = tiwi.text`
  absolute
  text-base
  font-semibold
  text-primary
`;

const Block = tiwi.view`
  absolute
  rounded-lg

  ${{
    hue: {
      blue: "bg-[#2f6fe0]",
      red: "bg-[#c8453c]",
    },
  }}
`;

// As dark as the compositor makes what is behind a question (render.rs, `BEHIND_QUESTION`).
const Dimmed = tiwi.view`
  absolute
  inset-0
  bg-[#0000004d]
`;

//
// Component.
//

const Asked: FC<AskedProps> = props => {
  const { question, isSlow = false } = props;

  return (
    <Fakes fakes={[fake(useWait, (until: number | undefined) => ({ left: until, isUnknown: false })), fake(useSlowCheck, () => ({ isSlow })), fake(useLayoutNames, (layouts: LockLayouts | undefined) => ({ names: layouts?.names ?? [] })), fake(useAskingName, (id: string | undefined) => ({ name: id === undefined ? undefined : APPS[id], isRead: true }))]}>
      <Screen role="none">
        <WallpaperField wallpaper={WALLPAPERS.warm} w={WIDTH} h={HEIGHT} />
        <Window role="none" style={{ abs: [24, 28], w: 300, h: 250 }}>
          <Words style={{ abs: [16, 12] }}>Trip to Lisbon</Words>
          <Block role="none" $hue="blue" style={{ abs: [16, 44], w: 268, h: 180 }} />
        </Window>
        <Window role="none" style={{ abs: [260, 190], w: 270, h: 220 }}>
          <Words style={{ abs: [16, 12] }}>Documents</Words>
          <Block role="none" $hue="red" style={{ abs: [16, 44], w: 180, h: 140 }} />
        </Window>
        <Dimmed role="none" />
        <AskedQuestion question={{ ...RESTART, ...question }} isOverPicture onSubmit={noop} />
      </Screen>
    </Fakes>
  );
};

//
// Entries.
//

const OPTIONS = { group: "Desktop/Administrator’s Question", size: [WIDTH, HEIGHT] as [number, number], padding: 0 };

export const Restart = entry("A restart", () => <Asked />, OPTIONS);
export const Typed = entry("Typed, with Caps Lock", () => <Asked question={{ typed: 7, isCapsLockOn: true }} />, OPTIONS);
export const Checking = entry("Checking", () => <Asked question={{ typed: 7, check: "checking" }} />, OPTIONS);
export const Slow = entry("Still checking", () => <Asked question={{ typed: 7, check: "checking" }} isSlow />, OPTIONS);
export const Incorrect = entry("Incorrect password", () => <Asked question={{ check: "wrong" }} />, OPTIONS);
export const Wait = entry("Too many attempts", () => <Asked question={{ check: "wrong", until: 290, moreAdministrators: 1 }} />, OPTIONS);
export const NoMemory = entry("Not enough memory", () => <Asked question={{ check: "cannot", why: "memory" }} />, OPTIONS);
export const NoAdministrator = entry("No longer an administrator", () => <Asked question={{ check: "cannot", why: "not_administrator" }} />, OPTIONS);
export const Several = entry("Several administrators", () => <Asked question={{ administrators: [ADA, TOM], chosen: 1, moreAdministrators: 3 }} />, OPTIONS);
export const Layouts = entry("Several keyboard layouts", () => <Asked question={{ layouts: { names: ["English (US)", "French"], on: 1 }, typed: 4 }} />, OPTIONS);
export const ShutDown = entry("A shutdown, with many signed in", () => <Asked question={{ what: "shutDown", people: [MARIE, TOM], morePeople: 4 }} />, OPTIONS);
export const Network = entry("Another person's network", () => <Asked question={{ what: "forgetNetwork", thing: "Costa Home" }} />, OPTIONS);
export const Device = entry("A device that nobody is named for", () => <Asked question={{ what: "forgetDevice", thing: "Kitchen Speaker", people: [] }} />, OPTIONS);
export const AppData = entry("One's own app data", () => <Asked question={{ what: "appData", people: [] }} />, OPTIONS);

const OWN = { ...OPTIONS, group: "Desktop/Is It Really You" };
// The ordinary one: until the catalogue signs names, an app's is only its own word.
export const ReauthenticateSays = entry("It is you, by the app’s word", () => <Asked question={asked("reauthenticate", "appSays")} />, OWN);
export const ReauthenticateSure = entry("It is you, from the catalogue", () => <Asked question={asked("reauthenticate", "catalogue")} />, OWN);
export const ReauthenticateProgram = entry("It is you, a program", () => <Asked question={asked("reauthenticate", "notKnown")} />, OWN);
export const UnlockSure = entry("Unlock, from the catalogue", () => <Asked question={asked("unlock", "catalogue")} />, OWN);
export const UnlockSays = entry("Unlock, by the app’s word", () => <Asked question={asked("unlock", "appSays")} />, OWN);
export const UnlockProgram = entry("Unlock, a program", () => <Asked question={asked("unlock", "notKnown")} />, OWN);
export const CommandSure = entry("A command in a terminal, from the catalogue", () => <Asked question={asked("commandLine", "catalogue")} />, OWN);
export const CommandSays = entry("A command in a terminal, by the app’s word", () => <Asked question={asked("commandLine", "appSays")} />, OWN);
export const CommandProgram = entry("A command in a terminal, a program", () => <Asked question={asked("commandLine", "notKnown")} />, OWN);
export const KeySure = entry("A key, from the catalogue", () => <Asked question={asked("sshAgent", "catalogue")} />, OWN);
export const KeySays = entry("A key, by the app’s word", () => <Asked question={asked("sshAgent", "appSays")} />, OWN);
export const KeyProgram = entry("A key, a program", () => <Asked question={asked("sshAgent", "notKnown")} />, OWN);
export const OtherSure = entry("Something else, from the catalogue", () => <Asked question={asked("else", "catalogue")} />, OWN);
export const OtherSays = entry("Something else, by the app’s word", () => <Asked question={asked("else", "appSays")} />, OWN);
export const OtherProgram = entry("Something else, a program", () => <Asked question={asked("else", "notKnown")} />, OWN);
export const Elsewhere = entry("Not in front: a press first", () => <Asked question={{ ...asked("unlock", "appSays"), hasKeys: false }} />, OWN);
export const OwnTyped = entry("Typed", () => <Asked question={{ ...asked("unlock", "appSays"), typed: 7 }} />, OWN);
export const OwnIncorrect = entry("Incorrect password, one’s own", () => <Asked question={{ ...asked("unlock", "appSays"), check: "wrong" }} />, OWN);
export const LongName = entry("A name that reads as ours", () => <Asked question={asked("reauthenticate", "appSays", "com.example.Long")} />, OWN);
