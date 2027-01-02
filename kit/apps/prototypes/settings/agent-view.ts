// Going into one agent's account from the list of them (T372), however deep the list is drawn: the
// window gives the way there, and the list calls it.
import { createContext } from "react";

export const AgentViewContext = createContext<(account: string) => void>(() => {});
