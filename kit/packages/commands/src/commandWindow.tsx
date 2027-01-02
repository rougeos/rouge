// A window's commands (docs/commands.md, "Scopes and dispatch"): the scope at the root of a
// window, with its registry. While the window is active it hears the window's keys, the mouse's
// back and forward buttons, the items of its menus that are run from outside and which text field has
// the focus, and publishes its commands to the core, where the inspect interface (and later the
// shell's menu bar) reads them. It draws again
// whenever the registry changes (its children do not), and looks for conflicts then: after the commit
// that changed the registry, never in the middle of one (D220: a conflict throws in a development
// build).
import { useLocale } from "@rouge-kit/intl";
import { addFieldListener, addKeyListener, addMenuItemListener, addNavigateListener, native, SurfaceContext, WindowActionsContext } from "@rouge-kit/react";
import { createContext, useContext, useEffect, useLayoutEffect, useMemo, type FC, type ReactNode } from "react";
import type { Command } from "./command.ts";
import { CommandPlaceContext, useRegistryVersion } from "./hooks.ts";
import type { CommandRegistry } from "./registry.ts";

//
// Constants.
//

/** False over a window that is not the front one, where a canvas entry draws a desktop with several
 *  apps' windows in one: no window in it has the keys or publishes commands. */
export const FrontWindowContext = createContext(true);

const NONE: readonly Command[] = [];

//
// Props.
//

export interface CommandWindowProps {
  /** The window's registry (useCommandRegistry): its shortcut table and its menu bar. */
  readonly registry: CommandRegistry;
  /** Whether this window has the keys and publishes its commands. Default true; false for a
   *  window that is not the front one where several are drawn in one (the desktop prototype). */
  readonly isActive?: boolean;
  /** The commands of the app's own that a web page never takes (a browser's New Tab and its address),
   *  beside Close Window and Quit. Every other shortcut goes to a page first, and comes to the window
   *  if the page has no use for it. */
  readonly keptFromPages?: readonly Command[];
  readonly children: ReactNode;
}

//
// Component.
//

export const CommandWindow: FC<CommandWindowProps> = props => {
  const { registry, isActive: isAsked = true, keptFromPages = NONE, children } = props;
  const isActive = useContext(FrontWindowContext) && isAsked;
  useRegistryVersion(registry);
  registry.verify();
  // The publication holds the titles as text: published again in another language.
  const { language } = useLocale();
  const actions = useContext(WindowActionsContext);
  useLayoutEffect(() => registry.setWindowActions(actions), [registry, actions]);
  useLayoutEffect(() => registry.setKeptFromPages(keptFromPages), [registry, keptFromPages]);
  const place = useMemo(() => ({ registry, scope: registry.root }), [registry]);
  const surface = useContext(SurfaceContext);
  useEffect(() => (isActive ? addKeyListener((e) => registry.key(e), surface, true) : undefined), [registry, isActive, surface]);
  useEffect(() => (isActive ? addNavigateListener((to) => { registry.navigate(to); }, surface) : undefined), [registry, isActive, surface]);
  useEffect(() => (isActive ? addMenuItemListener((number) => { registry.runMenuItem(number); }, surface) : undefined), [registry, isActive, surface]);
  useEffect(() => {
    if (!isActive) {
      return undefined;
    }
    const stop = addFieldListener((field) => registry.setField(field), surface);
    return () => {
      stop();
      registry.setField(undefined);
    };
  }, [registry, isActive, surface]);
  // Published in the batch of the commit that changed it: computed when the batch is sent. Withdrawn as this one
  // goes or another is active, unless that one publishes its own in the same commit.
  useLayoutEffect(() => {
    if (!isActive) {
      return undefined;
    }
    const publish = () => native.publishCommands(() => registry.snapshot(), surface);
    publish();
    const stop = registry.subscribe(publish);
    return () => {
      stop();
      native.publishCommands(() => null, surface);
    };
  }, [registry, isActive, surface, language]);

  return <CommandPlaceContext.Provider value={place}>{children}</CommandPlaceContext.Provider>;
};
