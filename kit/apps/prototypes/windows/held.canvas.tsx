// Trial only (T1123): the windows' page held part way through an opening or a closing, for
// `kit-canvas snapshot`, which presses no knob. The knobs are set before the page's first render.
import { entry, setKnobs } from "@rouge-kit/canvas";
import { useRef, type FC, type ReactNode } from "react";
import { WindowAnimations } from "./windows.canvas.tsx";

const Held: FC<{ readonly knobs: Record<string, unknown> }> = ({ knobs }) => {
  const isSet = useRef(false);
  if (!isSet.current) {
    isSet.current = true;
    setKnobs(knobs, true);
  }
  return <Page />;
};
const Page: FC = () => WindowAnimations.render() as ReactNode as never;

const { group, size, padding, db, now } = WindowAnimations;

const held = (name: string, knobs: Record<string, unknown>) =>
  entry(`Held ${name}`, () => <Held key={name} knobs={knobs} />, { group, size, padding, db, now });

export const Rest = held("rest", {});
export const TiltOpen = held("tilt open 30", { kind: "top", holdSide: "open", hold: 0.3 });
export const TiltClose = held("tilt close 15", { kind: "top", holdSide: "close", hold: 0.15 });
export const FadeOpen = held("fade open 50", { kind: "fade", holdSide: "open", hold: 0.5 });
export const StretchOpen = held("stretch open 30", { kind: "stretch", holdSide: "open", hold: 0.3 });
