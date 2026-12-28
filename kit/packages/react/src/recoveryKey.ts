// A recovery key that the framework draws itself (D248, T1984, docs/proposals/password-field.md, section 4):
// the native part reads it from the service's answer, keeps it and draws it (kit_core's recovery_keys), and
// the app has this handle. `RecoveryKeyText` shows it. A stand-in for a test or a canvas has no native part:
// its handle carries its own made-up key, which the same component draws.
import { loadHost, type NativeHost } from "./platform.ts";

/** Every key that is not wiped yet, for when the app's code is loaded anew. */
const live = new Set<RecoveryKey>();

export class RecoveryKey {
  /** The native part's number for it. Undefined: a stand-in's. */
  readonly #number: number | undefined;
  #text: string;
  #isDrawn = false;
  #isForgotten = false;
  /** How many elements on screen have it. */
  #shownBy = 0;
  readonly #listeners = new Set<() => void>();

  /** `key`: the native part's number, or a stand-in's own text. */
  constructor(key: number | string) {
    this.#number = typeof key === "number" ? key : undefined;
    this.#text = typeof key === "string" ? key : "";
    live.add(this);
  }

  /** Whether it has been drawn: until then nobody can have read it. */
  get isShown(): boolean {
    if (this.#isForgotten) return false;
    return this.#number === undefined ? this.#isDrawn : (loadHost().recoveryKeyDrawn?.(this.#number) ?? false);
  }

  get isForgotten(): boolean {
    return this.#isForgotten;
  }

  /** Wipes it: what drew it draws nothing from here on, and its offer is over. */
  forget(): void {
    if (this.#isForgotten) return;
    this.#isForgotten = true;
    this.#text = "";
    live.delete(this);
    if (this.#number !== undefined) loadHost().forgetRecoveryKey?.(this.#number);
    // One that throws does not keep the others from hearing of it.
    for (const listener of this.#listeners) {
      try {
        listener();
      } catch (error) {
        console.error("a recovery key was wiped, and what listens to it failed:", error);
      }
    }
  }

  readonly subscribe = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => void this.#listeners.delete(listener);
  };

  /** For the reconciler: an element with it is on screen, until the function given back is called. With the
   *  last one gone it is wiped, after this turn's work: an element that takes another's place keeps it. */
  hold(): () => void {
    this.#shownBy++;
    return () => {
      if (--this.#shownBy === 0) {
        queueMicrotask(() => {
          if (this.#shownBy === 0) this.forget();
        });
      }
    };
  }

  /** What the element that draws it sends. For the reconciler and for a stand-in's test, which has no
   *  window: a stand-in's key counts as drawn from here on. */
  wire(): { readonly recovery_key?: number; readonly text?: string } {
    if (this.#isForgotten) return {};
    if (this.#number !== undefined) return { recovery_key: this.#number };
    this.#isDrawn = true;
    return { text: this.#text };
  }
}

/** Before the app's code is loaded anew: every key is wiped, which ends its offer, and every read of one
 *  is cut. */
export function forgetRecoveryKeys(): void {
  // The native part first, which needs nothing of the app's to work.
  (globalThis as { __kitHost?: NativeHost }).__kitHost?.forgetRecoveryKey?.();
  for (const key of live) key.forget();
}
