// Between a launch action and one window: what the launch asks of it about Trash, and what the
// window says of itself. It lives as long as the window, so a request ends with it.
import { createContext } from "react";

export class TrashRequest {
  /** Whether the window shows Trash. Undefined until it has drawn. */
  isShown: boolean | undefined;
  /** A question or report of removing stands in the window, or it is removing. */
  isBusy = false;
  private isWanted = false;
  private readonly listeners = new Set<() => void>();

  /** The window owes the question of Empty Trash, once it has read Trash. */
  isEmptyWanted = () => this.isWanted;

  askToEmpty() {
    this.set(true);
  }

  forget() {
    this.set(false);
  }

  subscribe = (notify: () => void) => {
    this.listeners.add(notify);
    return () => { this.listeners.delete(notify); };
  };

  private set(isWanted: boolean) {
    this.isWanted = isWanted;
    this.listeners.forEach(notify => notify());
  }
}

export const TrashRequestContext = createContext<TrashRequest | undefined>(undefined);
