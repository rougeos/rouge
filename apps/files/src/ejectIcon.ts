// The eject icon in two drawings, for the comparison in the canvas alone (T2031): to come out with the owner's choice.
import { createContext } from "react";
import { eject, type Icon } from "@rouge-kit/icons";

/** Filled out to the outline's own outer edge, so that both are as large. */
export const ejectFilled: Icon = {
  name: "eject-filled",
  o: "",
  f: "M4 13.875A1.875 1.875 0 0 1 2.65 10.697L9.907 3.029A2.875 2.875 0 0 1 14.093 3.029L21.35 10.697A1.875 1.875 0 0 1 20 13.875Z M4 16.125H20A1.875 1.875 0 0 1 21.875 18V20A1.875 1.875 0 0 1 20 21.875H4A1.875 1.875 0 0 1 2.125 20V18A1.875 1.875 0 0 1 4 16.125Z",
};

export const EjectIconContext = createContext<Icon>(eject);
