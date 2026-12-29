// The question for an administrator on the canvas (T2380), as the locked screen's program draws it, in each state
// the compositor can tell it of. Behind it is a plain ground, dimmed: on the desktop the compositor dims what is
// there. Every name is made up.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { AdministratorQuestion } from "./administratorQuestion.tsx";
import type { AdministratorQuestion as Question, LockLayouts, NamedPerson } from "./lockLine.ts";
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
  number: "1", screen: "eDP-1", what: "restart", thing: undefined, people: [MARIE], morePeople: 0, administrators: [ADA], moreAdministrators: 0, chosen: 0,
  typed: 0, isCapsLockOn: false, check: "ready", until: undefined, why: undefined, layouts: undefined,
};

const noop = () => undefined;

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

const Behind = tiwi.view`
  size-full
  bg-surface-2
`;

const Dimmed = tiwi.view`
  size-full
  bg-scrim
`;

//
// Component.
//

const Asked: FC<AskedProps> = props => {
  const { question, isSlow = false } = props;

  return (
    <Fakes fakes={[fake(useWait, (until: number | undefined) => ({ left: until, isUnknown: false })), fake(useSlowCheck, () => ({ isSlow })), fake(useLayoutNames, (layouts: LockLayouts | undefined) => ({ names: layouts?.names ?? [] }))]}>
      <Behind role="none">
        <Dimmed role="none">
          <AdministratorQuestion question={{ ...RESTART, ...question }} onSubmit={noop} />
        </Dimmed>
      </Behind>
    </Fakes>
  );
};

//
// Entries.
//

const OPTIONS = { group: "Desktop/Administrator’s Question", size: [560, 440] as [number, number], padding: 0 };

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
