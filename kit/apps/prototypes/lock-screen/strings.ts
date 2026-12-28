// The lock screen prototype's English strings (D75: strings live here, not in the components).

/** The prototype's time, in minutes since midnight: 10:24. */
export const LOCK_MINUTES = 10 * 60 + 24;

export const strings = {
  lockScreen: "Lock Screen",
  users: "Users",
  clock: "Clock",
  /** The field's accessible name: whose password it takes. */
  passwordFor: (name: string) => `Password for ${name}`,
  password: "Password",
  submit: "Sign In",
  back: "Back",
  signedIn: "Signed in",
  /** A user's button: the name, and the session behind it when there is one. */
  userLabel: (name: string, isSignedIn: boolean) => (isSignedIn ? `${name}, signed in` : name),
  checking: "Checking…",
  refused: "Incorrect password. Try again.",
  tooMany: (seconds: number) => `Too many attempts. Try again in ${seconds} seconds.`,
  capsLock: "Caps Lock is on",
  unlocked: (name: string) => `Unlocked: ${name}`,
  lockAgain: "Lock Again",
  pressAnyKey: "Press any key or click to sign in",
  moreUsers: (n: number) => `${n} more`,
  // Layout D's other people, in the bar.
  people: "People",
  otherPeople: "Other People",
  morePeople: (n: number) => `${n} more people`,
  // The controls at the edges.
  controls: "System",
  status: "Status",
  accessibility: "Accessibility",
  screenReader: "Screen Reader",
  largerText: "Larger Text",
  highContrast: "High Contrast",
  onScreenKeyboard: "On-Screen Keyboard",
  keyboardLayout: "Keyboard Layout",
  layouts: ["U.S.", "French", "German", "Japanese"] as const,
  network: "Wi-Fi: Home",
  /** Layout D's Wi-Fi menu (T310): the networks in reach, made up. */
  wifi: "Wi-Fi",
  networks: ["Home", "Home 5G", "Corner Café", "Library"] as const,
  battery: "Battery: 82%",
  wired: "Ethernet: Connected",
  power: "Power",
  sleep: "Sleep",
  restart: "Restart",
  shutDown: "Shut Down",
  // Time: the prototype's clock starts at 10:24 (LOCK_MINUTES).
  time: (minutes: number) => `${Math.floor(minutes / 60) % 24}:${String(minutes % 60).padStart(2, "0")}`,
  date: "Tuesday, March 3",
};
