// The made-up people of the lock screen prototype (T205): a name, the color of their picture (a
// disc with their initials: no photographs), and whether they have a session open behind the
// screen (D22: several people may be signed in at once). The made-up password that every one of
// them is accepted with in the canvas is PASSWORD.

//
// Types.
//

export interface LockUser {
  readonly id: string;
  readonly name: string;
  /** The picture's color; also what a background drawn "in the user's color" takes. */
  readonly color: string;
  readonly isSignedIn: boolean;
}

//
// Constants.
//

/** What the canvas accepts; anything else is refused. */
export const PASSWORD = "letmein";

/** Refusals before the field is closed for a while (macOS and Windows count about this many). */
export const ATTEMPTS = 5;

export const USERS: readonly LockUser[] = [
  { id: "ada", name: "Ada Brennan", color: "#3b82c4", isSignedIn: true },
  { id: "tomas", name: "Tomás Ruiz", color: "#c4503b", isSignedIn: false },
  { id: "mei", name: "Mei Tanaka", color: "#3faa5a", isSignedIn: true },
  { id: "olu", name: "Olu Adeyemi", color: "#8b5cc4", isSignedIn: false },
  { id: "ines", name: "Inès Laurent", color: "#c48a2f", isSignedIn: false },
  { id: "sam", name: "Sam Novak", color: "#2fa6a0", isSignedIn: false },
  { id: "priya", name: "Priya Raman", color: "#c43b86", isSignedIn: false },
  { id: "jonas", name: "Jonas Berg", color: "#5a6fd1", isSignedIn: false },
  { id: "lea", name: "Léa Martin", color: "#7a9a2f", isSignedIn: false },
  { id: "kofi", name: "Kofi Mensah", color: "#b8632a", isSignedIn: false },
  { id: "anya", name: "Anya Volkova", color: "#4a90a8", isSignedIn: false },
  { id: "ravi", name: "Ravi Shah", color: "#9c4ab0", isSignedIn: false },
];

/** The first `n` people. */
export const usersOf = (n: number): readonly LockUser[] => USERS.slice(0, n);

/** A person's initials: the first letter of their first and last names. */
export const initialsOf = (name: string): string =>
  name.split(" ").filter(w => w.length > 0).map(w => w[0]!).slice(0, 2).join("").toUpperCase();
