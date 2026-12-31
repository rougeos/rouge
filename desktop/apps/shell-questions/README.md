# The desktop's questions

The system's questions, drawn by the desktop's one program. The head of each file in `src/` says its rules.

## `reached`: a contract proposed, not built (T2910)

The notice has words for it; the flow does not draw it yet (`questionFlow.ts`, `ALONE_WORDS`), until it is
settled what is asked and when.

- **The question:** as the microphone's: `Watch` says kind `alone` and one permission,
  `{ word: "reached", on: false, reason? }`. Allow and Don't Allow are `Answer`; closing is `Close`, which
  the service keeps as a no.
- **How the system knows that a desktop can draw a word:** today nothing tells it. `Watch` takes no
  parameter and the service refuses one it does not know. The microphone's question relies on the desktop
  and the service being of one image. So: ask `reached` only from a commit that has the desktop's half. If
  a check in the running system is wanted, the desktop can ship a list of the words it draws alone for the
  image to install and the service to read.
- **A desktop that does not know a word** draws nothing and never calls `Shown`, so nothing is answered or
  kept, and the app stays refused. The service lets the question stand, and after 10 seconds puts it behind
  any other in line. But the service asks its `alone` questions one at a time (`ask_alone`): while this one
  stands, no other app's microphone question is put. So it must not ask a desktop for a word it cannot draw.
