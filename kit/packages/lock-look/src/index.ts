// The look of the lock screen as the owner settled it (T205, T232, T310, T1618; design/lock-screen.md):
// its parts, where they stand, and the way from it into the desktop. It draws and tells; it holds no
// words, reads nothing of the computer and never takes a password.
export { Avatar, type AvatarMeasure } from "./avatar.tsx";
export { DesktopTransition, LOCKING, SIGN_IN } from "./desktopTransition.tsx";
export { Frost } from "./frost.ts";
export { GlassLook, type GlassLookValue, type GlassVersion } from "./glassLook.ts";
export { GoldBackground, TIME_LOOK, type BackgroundDensity, type GoldLight, type TimeLook } from "./goldBackground.tsx";
export { LeavingScreen, type LockLeaving, type SceneMotion } from "./leavingScreen.tsx";
export { LockBar } from "./lockBar.tsx";
export { LockBarItems, type LockBarItem, type LockBarKeys } from "./lockBarItems.tsx";
export { LockClock } from "./lockClock.tsx";
export { dayTop, LockDay } from "./lockDay.tsx";
export { LockField } from "./lockField.tsx";
export { LockGlass } from "./lockGlass.tsx";
export { LockPeople, type LockPeopleEntry } from "./lockPeople.tsx";
export { LockPerson } from "./lockPerson.tsx";
export { LockPrompt } from "./lockPrompt.tsx";
export { LockSubmit } from "./lockSubmit.tsx";
export { personColor } from "./personColor.ts";
export { barInset, clockTop, PROMPT, promptTop } from "./places.ts";
export { SecretField } from "./secretField.tsx";
export { inksByPlace, inksTogether, LockInk, type Ink, type InkText, type LockInkValue, type Under } from "./lockInk.ts";
export { LockShade } from "./lockShade.tsx";
