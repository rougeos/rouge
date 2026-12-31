# The desktop's questions

The system's questions, drawn by the desktop's one program. The head of each file in `src/` says its rules.

## One thing an app wants now (`alone`)

`com.rougeos.Permissions` puts it; `questionNotice.tsx` draws it. The interface is the service's
([com.rougeos.Permissions.varlink](../../../os/services/permissions/com.rougeos.Permissions.varlink)); this is what the two sides hold each other to.

**Which words this desktop draws:** [alone-words](alone-words), one a line. An image installs it with the
desktop, and the service asks about a word that came after the microphone only where the list has it.
Nothing else tells the service: `Watch` takes no parameter, and a service from before one refuses it.

**`reached`** (other devices on the network may find the app and connect to it, D454):

- The question: `Watch` says kind `alone` and one permission, `{ word: "reached", on: false, reason? }`.
- The desktop calls `Shown` once it is drawn. Allow and Don't Allow are `Answer` with
  `[{ word: "reached", yes }]`, counted only after half a second in sight and the compositor's word on the
  press. Escape and closing are `Close`, which the service keeps as a no. After any of these only
  Settings changes it.
- Never in a `first` or `update` question: the desktop has no row for it there, so it would be kept as a no.
- **A desktop from before the word** draws nothing for it and never calls `Shown`, so nothing is answered
  or kept. The app stays refused and nothing waits for the question; the service puts it behind the
  others after 10 seconds, so another question can wait that long. It is asked once a desktop draws it.
- **A system from before it** never asks, and nothing changes.
