// Who records, or wants to (D87): method `Uses` of com.rougeos.Permissions, for the sign in the menu bar
// and on the lock screen. Its names and bounds are those of the service's interface file.
//
// An empty list says that nobody records. "Not known" is another thing: the source is then `unknown`, as
// when the connection ends, also before the first answer, or `noService` on an image that cannot say.
// Neither is ever to be shown as nobody.
import { followAlways } from "./followAlways.ts";
import type { ServiceMethod } from "./serviceCall.ts";
import { countOf, fieldsOf, listOf, oneOf, textOf } from "./serviceRead.ts";
import { PERMISSIONS_SOCKET } from "./permissionQuestions.ts";
import type { OwnSource } from "./sources.ts";
import { cleaned, StrangerName } from "./strangerName.ts";

/** What one program does with one word now. */
export interface DeviceUse {
  /** `microphone`; `camera`, `screen` and others to come. A word that is not known is kept: whoever draws
   *  decides what it has a sign for. */
  readonly word: string;
  /** `open`: it records. `waiting`: it hears silence until the person has answered. `refused`: it tried
   *  after a no, told for a few seconds. */
  readonly state: "open" | "waiting" | "refused";
  /** The app's id. Left out for a program that is in no sandbox, or in one that cannot be named. */
  readonly app?: string;
  /** Without `app`: what the program calls itself, which nobody checked. It is to be said so: "a program
   *  that calls itself …". Left out where it calls itself nothing. */
  readonly name?: StrangerName;
  /** When it came to this state, in seconds of the clock that runs through sleep (CLOCK_BOOTTIME). */
  readonly since: number;
}

const STATES = ["open", "waiting", "refused"] as const;
/** The service's own bounds. An answer past one is no answer, and who records is then not known. */
const MOST_USES = 64;
const LONGEST_NAME = 128;
const LONGEST_ID = 255;
const LONGEST_ANSWER = 1 << 17;

function textWithin(value: unknown, most: number): string {
  const text = textOf(value);
  if ([...text].length > most) throw new Error("a text past its bound");
  return text;
}

function readUse(item: unknown): DeviceUse | undefined {
  const o = fieldsOf(item);
  const word = textWithin(o.word, LONGEST_NAME);
  const state = oneOf(o.state, STATES);
  const app = o.app === undefined || o.app === null ? undefined : textWithin(o.app, LONGEST_ID);
  const name = cleaned(textWithin(o.name, LONGEST_NAME));
  const since = countOf(o.since);
  // A state to come is left out, as the interface has it of every word that is not known.
  if (state === "not-known") return undefined;
  return { word, state, app, name: app === undefined && name !== "" ? new StrangerName(name) : undefined, since };
}

function readUses(answer: unknown): readonly DeviceUse[] {
  const uses = listOf(fieldsOf(answer).uses, readUse);
  if (uses.length > MOST_USES) throw new Error("a list past its bound");
  return uses.filter((use) => use !== undefined);
}

/** The source of the service at `socket`: a test's stand-in gives its own (`startFakePermissions`). An app
 *  takes `deviceUses`. */
export function deviceUsesAt(socket: { readonly path: string } | { readonly perPerson: string }): OwnSource<readonly DeviceUse[]> {
  const uses: ServiceMethod<Record<string, never>, readonly DeviceUse[]> = {
    service: { interface: "com.rougeos.Permissions", socket }, method: "Uses", read: readUses, isSubscription: true, maxBytes: LONGEST_ANSWER,
  };
  return {
    family: "uses",
    name: "permissions.uses",
    observe: (onValue, onNoService, onUnknown) => followAlways(uses, { name: "permissions.uses", onValue, onLost: () => {}, onNoService, onUnknown }),
  };
}

/** Who records now. */
export const deviceUses: OwnSource<readonly DeviceUse[]> = deviceUsesAt({ perPerson: PERMISSIONS_SOCKET });
