// Forced interaction states, for previews and snapshots.
//
// Pressed, keyboard focus and open cannot be shown by a component's own props: they come from
// input. A preview (the canvas, a snapshot, an agent's request) may force them. A component takes
// `forceState` and passes it down through `forced()`; outside a <Preview> it is ignored, so an app
// can never ship a control stuck in a state.
//
//   <Preview><Button forceState={["press"]}>Save</Button></Preview>
//
// A control that a component draws itself, where no prop reaches it (an item of the bar, a tile's
// chevron), is named by its testID instead, so that a canvas entry shows a whole screen held pressed:
//
//   <Preview forced={{ "menu-bar-wifi": ["press"] }}><TopBar /></Preview>
//
// The mechanism is one host prop (`forceState` on the element that paints the state, which the
// core turns into the press or focus look; docs/protocol.md) plus `open`, which is the component
// state the control already has (aria-expanded). A tool outside React can set the same host prop
// on any element.
import { createContext, useContext, type FC, type ReactNode } from "react";

//
// Types.
//

/** A state a preview may force: pressed, keyboard focus (the ring shows), or open (a trigger whose popup is open). */
export type ForcedState = "press" | "focus" | "open";

//
// Constants.
//

/** Undefined outside a preview; in one, the states forced on controls by their testID. */
const PreviewContext = createContext<Readonly<Record<string, readonly ForcedState[]>> | undefined>(undefined);

//
// Props.
//

export interface PreviewProps {
  /** By a control's testID (under a menu, the menu's): the states it is drawn in. */
  readonly forced?: Readonly<Record<string, readonly ForcedState[]>>;
  readonly children: ReactNode;
}

//
// Component.
//

/** Marks a subtree as a preview: components inside honour `forceState`. */
export const Preview: FC<PreviewProps> = props => {
  const { forced, children } = props;
  const outer = useContext(PreviewContext);
  return <PreviewContext.Provider value={{ ...outer, ...forced }}>{children}</PreviewContext.Provider>;
};

/** The states to force on a control, or nothing outside a preview. */
export function useForced(force: readonly ForcedState[] | undefined, testID?: string) {
  const preview = useContext(PreviewContext);
  const named = testID === undefined ? undefined : preview?.[testID];
  const all = named ? [...named, ...(force ?? [])] : force;
  const on = preview && all?.length ? all : undefined;
  const host = on?.filter((s): s is "press" | "focus" => s !== "open");
  return {
    /** The host prop for the element that paints press and focus. */
    forceState: host?.length ? host : undefined,
    open: !!on?.includes("open"),
  };
}

/** Whether this is a preview. An overlay shown open in a preview is not modal, so it does not
 *  take the canvas's own controls (or a snapshot's reading of the window) away. */
export function useInPreview() {
  return useContext(PreviewContext) !== undefined;
}
