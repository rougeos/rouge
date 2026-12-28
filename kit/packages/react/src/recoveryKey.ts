// A recovery key that the framework draws itself (D248, T1984, docs/proposals/password-field.md, section 4):
// the native part reads it from the service's answer, keeps it and draws it (kit_core's recovery_keys), and
// the app has this handle. `RecoveryKeyText` shows it. A stand-in for a test or a canvas has no native part:
// its handle carries its own made-up key, which the same component draws.
import { loadHost } from "./platform.ts";

export class RecoveryKey {
  /** The native part's number for it. Undefined: a stand-in's. */
  readonly #number: number | undefined;
  #text: string;
  #isDrawn = false;
  #isForgotten = false;
  readonly #listeners = new Set<() => void>();

  /** `key`: the native part's number, or a stand-in's own text. */
  constructor(key: number | string) {
    this.#number = typeof key === "number" ? key : undefined;
    this.#text = typeof key === "string" ? key : "";
  }

  /** Whether it has been drawn: until then nobody can have read it. */
  get isShown(): boolean {
    if (this.#isForgotten) return false;
    return this.#number === undefined ? this.#isDrawn : (loadHost().recoveryKeyDrawn?.(this.#number) ?? false);
  }

  get isForgotten(): boolean {
    return this.#isForgotten;
  }

  /** Wipes it: what drew it draws nothing from here on. */
  forget(): void {
    if (this.#isForgotten) return;
    this.#isForgotten = true;
    this.#text = "";
    if (this.#number !== undefined) loadHost().forgetRecoveryKey?.(this.#number);
    for (const listener of this.#listeners) listener();
  }

  readonly subscribe = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => void this.#listeners.delete(listener);
  };

  /** What the element that draws it sends. For the reconciler and for a stand-in's test, which has no
   *  window: a stand-in's key counts as drawn from here on. */
  wire(): { readonly recovery_key?: number; readonly text?: string } {
    if (this.#isForgotten) return {};
    if (this.#number !== undefined) return { recovery_key: this.#number };
    this.#isDrawn = true;
    return { text: this.#text };
  }
}
