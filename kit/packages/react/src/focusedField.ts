// The text field with the focus, for what has an edit done in it from outside: Edit > Copy in a menu
// (@rouge-kit/commands). The backend tells which field that is and what it can do, when either
// changes (docs/protocol.md, `edits`). A menu takes the focus while it is open; the field it opened
// over stays the one told.
import { surfaceOf, type Surface, type Told } from "./surfaces.ts";

/** An edit that a text field does itself, by its key and from the Edit menu. A document also has
 *  `taskList`: the selected lines become tasks, or text again; from its title, a new task under it.
 *  The document has the focus after it, so that the person types on. */
export type FieldEdit = "undo" | "redo" | "cut" | "copy" | "paste" | "selectAll" | "taskList";

/** The text field with the focus. */
export interface FocusedField {
  /** The edits it can do now: Copy only with something selected, Undo only with something to undo. */
  readonly can: readonly FieldEdit[];
  /** Does one, as its key does in the field. */
  readonly edit: (edit: FieldEdit) => void;
}

// One value for the process's JavaScript thread, whichever copy of this module reads it (as
// displayScale.ts has its scale): the field last told, of whichever surface.
const lastField = (): Told<FocusedField | undefined> => ((globalThis as any).__kitFocusedField ??= { value: undefined, listeners: new Set<() => void>() });

function tell(told: Told<FocusedField | undefined>, field: FocusedField | undefined) {
  told.value = field;
  for (const listener of [...told.listeners]) listener();
}

/** The backend's `edits`, of the surface whose element is `root`, or of the window. */
export function setFocusedField(field: FocusedField | undefined, root: number | undefined): void {
  const surface = surfaceOf(root);
  if (surface) tell(surface.field, field);
  tell(lastField(), field);
}

/** Calls `hear` with the text field that has the focus, `undefined` for none: at once, and each time
 *  the field or what it can do changes. Returns the function that stops it. `surface`: in a program
 *  of several, the one whose fields are meant (`SurfaceContext`). */
export function addFieldListener(hear: (field: FocusedField | undefined) => void, surface?: Surface): () => void {
  const told = surface?.field ?? lastField();
  const listener = () => hear(told.value);
  told.listeners.add(listener);
  listener();
  return () => {
    told.listeners.delete(listener);
  };
}
