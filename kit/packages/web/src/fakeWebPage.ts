// A page with made-up state for the canvas and for an app's tests: no engine runs, and a view shows an empty
// place. Nothing is loaded: `go` leaves the address pending, and `close` closes it.
import type { OwnWebPage, WebPage, WebState } from "./openWebPage.ts";

//
// Function.
//

export function fakeWebPage(made: Partial<WebState> = {}): WebPage {
  const listeners = new Set<() => void>();
  const viewers: object[] = [];
  let state: WebState = {
    address: "",
    pending: undefined,
    title: "",
    isLoading: false,
    canGoBack: false,
    canGoForward: false,
    error: undefined,
    life: "live",
    isAnswering: true,
    ...made,
  };

  const tell = () => listeners.forEach((listener) => listener());

  const become = (changes: Partial<WebState>) => {
    if (state.life !== "closed") {
      state = { ...state, ...changes };
      tell();
    }
  };

  const nothing = () => {};

  const page: OwnWebPage = {
    source: undefined,
    get state() {
      return state;
    },
    subscribe(listener) {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    claim(viewer) {
      viewers.push(viewer);
      tell();
      return () => {
        viewers.splice(viewers.lastIndexOf(viewer), 1);
        tell();
      };
    },
    viewer: () => viewers.at(-1),
    go: (address) => become({ pending: { address, isFromPerson: true }, error: undefined }),
    setFreeStrokes: nothing,
    back: nothing,
    forward: nothing,
    reload: nothing,
    stop: () => become({ pending: undefined, isLoading: false }),
    eval: nothing,
    close: () => become({ life: "closed", pending: undefined, isLoading: false }),
  };
  return page;
}
