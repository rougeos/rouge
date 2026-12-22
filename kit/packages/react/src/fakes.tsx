// Controller hooks and their fakes (kit/docs/app-structure.md). A controller is the hook through
// which an app's screen reaches the world outside it: its data, its commands, the state of an
// operation in flight. Declared with `controller()`, it can be replaced by a fake for a part of
// the tree (`<Fakes>`), so that a canvas entry or a test shows the screen's real components over
// made-up data. With no fake above it, the real hook runs: a shipped app pays one context read
// per call and nothing else.
import { createContext, Fragment, useContext, type FC, type ReactNode } from "react";

//
// Types.
//

// Any hook: the controller's own type is kept by the functions below.
type Hook = (...args: any[]) => any;

/** A controller and the hook that stands in for it: made by `fake()`. */
export interface Fake {
  readonly controller: Hook;
  readonly useFake: Hook;
}

//
// Constants.
//

// The real hook behind each controller, and a number for each, which names a set of fakes.
const reals = new WeakMap<Hook, { readonly useReal: Hook; readonly n: number }>();
let count = 0;

const FakesContext = createContext<ReadonlyMap<Hook, Hook> | undefined>(undefined);

/**
 * Declares a controller hook: `export const useTaskDetails = controller(function
 * useTaskDetails(folder: string, file: string): TaskDetailsController { … })`. Calling it calls
 * the fake given for it by the nearest `<Fakes>` above, else the real hook, with the same
 * arguments.
 */
export function controller<H extends Hook>(useReal: H): H {
  const useController = ((...args: Parameters<H>) => {
    const useHook = useContext(FakesContext)?.get(useController) ?? useReal;
    return useHook(...args);
  }) as H;
  reals.set(useController, { useReal, n: count++ });
  return useController;
}

/** A fake for a controller: a hook with the controller's own arguments and result. */
export function fake<H extends Hook>(controller: H, useFake: H): Fake {
  if (!reals.has(controller)) {
    throw new Error(`fake(): ${controller.name || "this hook"} was not declared with controller()`);
  }
  return { controller, useFake };
}

/** The real hook behind a controller, for a fake that changes part of what it returns, or a
 *  test that records it. */
export function realOf<H extends Hook>(controller: H): H {
  const real = reals.get(controller);
  if (!real) {
    throw new Error(`realOf(): ${controller.name || "this hook"} was not declared with controller()`);
  }
  return real.useReal as H;
}

//
// Props.
//

interface FakesProps {
  /** Added to the fakes of a `<Fakes>` above; a controller given here wins. */
  readonly fakes: readonly Fake[];
  readonly children: ReactNode;
}

//
// Component.
//

/** Its children call the fakes given here in place of their controllers. A change of which
 *  controllers are faked mounts the children again, so a component never mixes the hooks of a
 *  real controller and of a fake in one life. */
export const Fakes: FC<FakesProps> = props => {
  const { fakes, children } = props;
  const outer = useContext(FakesContext);
  const all = new Map(outer);
  fakes.forEach((f) => all.set(f.controller, f.useFake));
  const set = [...all.keys()].map((c) => reals.get(c)!.n).sort((a, b) => a - b).join(",");
  return (
    <FakesContext.Provider value={all}>
      <Fragment key={set}>{children}</Fragment>
    </FakesContext.Provider>
  );
};
