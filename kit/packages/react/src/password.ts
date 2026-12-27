// A password that a person types and the app never has (D248, docs/proposals/password-field.md). The
// text stays in the framework's native part. What the app holds is a handle: it says whether something
// was typed and whether two fields hold the same, and a call to one of our services takes it in the
// place of the text.
import { useLayoutEffect, useState, useSyncExternalStore } from "react";
import type { PasswordFieldName } from "./platform.ts";

/** The field of a password, and what its handle can have it do (reconciler.ts). `id`: its node. */
export interface PasswordField {
  readonly id: number;
  readonly password: Password;
  readonly clear: () => void;
  readonly focus: () => void;
  readonly isMounted: () => boolean;
}

interface State {
  readonly key: number;
  readonly repeats: Password | undefined;
  isEmpty: boolean;
  isSame: boolean;
  field: PasswordField | undefined;
  /** The passwords that repeat this one, of those with a field. */
  readonly repetitions: Set<Password>;
  onExpire: (() => void) | undefined;
  readonly listeners: Set<() => void>;
}

// Apart from the handle, so that a log, a file or a message it is put in has two booleans and no more.
const states = new WeakMap<Password, State>();
let lastKey = 0;

const stateOf = (password: Password) => states.get(password)!;

/** A password as the app has it: `usePassword`. */
export class Password {
  constructor(repeats?: Password) {
    if (repeats && stateOf(repeats).repeats) {
      throw new Error("usePassword: `repeats` is a password that repeats another. Give the one that both are to repeat.");
    }
    states.set(this, { key: ++lastKey, repeats, isEmpty: true, isSame: false, field: undefined, repetitions: new Set(), onExpire: undefined, listeners: new Set() });
  }

  /** Nothing is typed in its field. Read now, not as of the last render. */
  get isEmpty(): boolean { return stateOf(this).isEmpty; }

  /** Its field holds the same as the one it repeats, and not nothing. */
  get isSame(): boolean { return stateOf(this).isSame; }

  /** Empties its field. */
  clear(): void { stateOf(this).field?.clear(); }

  /** Gives its field the keyboard. */
  focus(): void { stateOf(this).field?.focus(); }

  toJSON(): { readonly isEmpty: boolean; readonly isSame: boolean } {
    return { isEmpty: this.isEmpty, isSame: this.isSame };
  }
}

export interface UsePasswordOptions {
  /** The password this one is typed to repeat: `isSame` is about the two. The first one given stays, and
   *  it repeats none itself. */
  readonly repeats?: Password;
  /** Its field was emptied because nobody had touched it for five minutes. The page empties what
   *  belongs with it. */
  readonly onExpire?: () => void;
}

/** A password for a `PasswordInput`. It is emptied when its field leaves, by `clear()`, and after five
 *  minutes without a key in it. */
export function usePassword(options: UsePasswordOptions = {}): Password {
  const { repeats, onExpire } = options;
  const [password] = useState(() => new Password(repeats));
  const state = stateOf(password);
  useLayoutEffect(() => {
    state.onExpire = onExpire;
    return () => { state.onExpire = undefined; };
  });
  useSyncExternalStore(
    (listener) => { state.listeners.add(listener); return () => { state.listeners.delete(listener); }; },
    () => (state.isEmpty ? 0 : 1) + (state.isSame ? 2 : 0),
  );
  return password;
}

// ------------------------------------------------------------------ for the reconciler

/** How a field is told which password it asks for. */
export function wirePassword(password: Password): object {
  const { key, repeats } = stateOf(password);
  return { key, repeats: repeats && stateOf(repeats).key };
}

/** The field of a password came, and holds nothing yet. It takes the place of the one before for good: that
 *  one is emptied, and does not count again when this one leaves. */
export function setPasswordField(field: PasswordField): void {
  const state = stateOf(field.password);
  const before = state.field;
  before?.clear();
  state.field = field;
  if (state.repeats) {
    stateOf(state.repeats).repetitions.add(field.password);
  }
  setTold(field.password, true, false);
  if (before && process.env.NODE_ENV !== "production") {
    // It may leave in the commit that brings this one, which is no mistake.
    queueMicrotask(() => {
      if (before.isMounted()) console.error("Two fields have the same password: only the newer one counts, and no call goes out. Give each its own usePassword().");
    });
  }
}

/** Its field left, with what was typed in it, unless another has taken its place already. */
export function leavePasswordField(field: PasswordField): void {
  const state = stateOf(field.password);
  if (state.field !== field) {
    return;
  }
  state.field = undefined;
  if (state.repeats) {
    stateOf(state.repeats).repetitions.delete(field.password);
  }
  setTold(field.password, true, false);
}

/** What the native part tells of a field (docs/protocol.md, `password`). */
export function hearPassword(field: PasswordField, told: { readonly empty: boolean; readonly same: boolean; readonly expired?: boolean }): void {
  const state = stateOf(field.password);
  if (state.field !== field) {
    return;
  }
  setTold(field.password, told.empty, told.same);
  if (told.expired) {
    state.onExpire?.();
  }
}

// ------------------------------------------------------------------ for a call (passwordCall.ts)

/** Its field now, and after it all that have to hold the same: of each password its own field, and no other
 *  that was given the same handle. None when it has no field itself. */
export function fieldsOf(password: Password): readonly PasswordField[] {
  if (!stateOf(password).field) {
    return [];
  }
  const first = stateOf(password).repeats ?? password;
  const alike = new Set([password, first, ...stateOf(first).repetitions]);
  return [...alike].map((one) => stateOf(one).field).filter((field) => field !== undefined);
}

/** What the native part knows a field by. */
export const nameOf = (field: PasswordField): PasswordFieldName => ({ id: field.id, key: stateOf(field.password).key });

function setTold(password: Password, isEmpty: boolean, isSame: boolean): void {
  const state = stateOf(password);
  if (state.isEmpty === isEmpty && state.isSame === isSame) {
    return;
  }
  state.isEmpty = isEmpty;
  state.isSame = isSame;
  for (const listener of [...state.listeners]) {
    listener();
  }
}
