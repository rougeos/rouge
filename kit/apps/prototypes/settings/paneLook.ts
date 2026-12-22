// How a pane lays out its settings, put to the owner as a choice (T372): `panels`, grouped rows on
// rounded panels with each row's description under its label (the leading candidate); `form`,
// the classic form of label column and controls, with no panels, descriptions under the control.
// A context, so that the same panes draw either way in the compare entry.
import { createContext } from "react";

export type PaneLook = "panels" | "form";

export const PaneLookContext = createContext<PaneLook>("panels");
