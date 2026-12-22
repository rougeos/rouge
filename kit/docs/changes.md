# What changed in the framework, for the people who write apps on it

A dated list, newest first, of every change on `main` that someone writing an app has to know
about: a prop renamed, removed or added, a control that behaves differently, a new control, a
change to the template, the commands or the checks, a change of the lock file.

Why it exists: the apps have a coordinator of their own since 2026-12-22, and the owner asked that
the two sides keep each other current (owner, 2026-12-21: "Occasionally, they'll need to coordinate
with you to fix/expand the case controls in kit to suit new edge cases in apps. You'll also need to
let them know about updates to kit, so that they can update apps in consequence.").

How it works, in both directions:

- **From the framework to the apps.** A change that an app's author must act on, or would want to
  use, gets an entry here in the same commit that lands it. The framework's coordinator checks this
  at each landing ([review-checklist.md](review-checklist.md)) and tells the apps' coordinator by
  message when an entry is marked **Act**.
- **From the apps to the framework.** A control that does not cover a case an app has, or a fault
  found in one, is a task of area `kit` on the board, created by the apps' coordinator: what the
  app needs, the smallest example that shows it, and what it blocks. The framework's coordinator
  places it ahead of work that only makes a brick better, and the fix lands in the library, for
  every app.

Each entry says what changed, and one of:

- **Act**: an app that uses it must change, and how.
- **New**: something an app can start using.
- **Note**: nothing to change; worth knowing.

## 2026-12-22

- **Note. A flick on Linux can go further than the finger moved** (T404): our compositor's
  mapping of a finger's travel can now grow with the fingers' speed (`set_scrolling`'s `top` and
  `v_grow`, desktop/compositor/README.md). Its default is unchanged until the owner has tried it on
  the hardware. Nothing to change in an app: the app still glides from what it receives.
- **Note. A flick glides the same however late an app reads it, on Linux** (T404): the renderer
  now times each Wayland scroll by the compositor's time for it, as it times one on macOS by the
  event's own time. Before, a busy app read a flick's movements together and its glide changed
  with the app's frames. The pin moved for it (to `de03c1af`, which holds this fix, `d86d455f`, and
  T410's; `kit/Cargo.lock` changed); nothing in an app changes.
- **New. A behaviour check of a flick read late** (`flick`, shard 2,
  `packages/components/test/flick.py`): three flicks sent under our compositor must each travel
  their expected distance, and as far when the app reads their movements a frame late, or all at
  once after the lift, as when it reads them at once.

- **Note. The renderer moved to a newer upstream** (T042). Nothing in what an app writes changed.
  On Linux a window can now be drawn by the GPU through Vulkan; the inspect interface's `window`
  answer says what drew it (`drawnOn`). Spell checking uses the renderer's own engine.
- **Note. A finger scroll on Linux moves a list by the distance the finger moved** (T369); it was
  about twelve times too far. Nothing to change in an app.

## 2026-12-21

- **Act. Text is written localized from the start** (T170, D95, D217; `packages/intl`): `<Tr>` for
  text an element draws, `` t`…` `` for a prop, `` t.string`…` `` for plain text handed to code
  that is not ours, `plural` and `select` for counts and choices. No table of strings. The rules
  are in [component-style.md](component-style.md), "Text". A second stage is about to land: the
  library's text props take a localized `Text`, and a build check reports text that is not wrapped.
- **New. An app from the template** (T244): `kit-react create`, with the commands to run, check and
  build it, in [making-an-app.md](making-an-app.md). Apps of ours will live under `apps/` at the
  repository's root once the workspace has moved there; an entry here will say when.
- **New. Spell checking in text fields**: the `spelling` prop (`"off"`, `"check"`, `"correct"`) on
  the text controls. Autocorrect (`"correct"`) is decided (D216) and not yet built.
- **New. `CrossFade`**, the standard blur cross-fade between two contents (D214), and
  **`AnimatedNumber`**, a number whose digits animate when it changes.
- **Act. A pressable element of an app starts from `tiwi(Pressable)`** (D212); what a parent gives
  a pressable control goes through `PressableContext`. No spreading of props.
- **Act. An app's logic lives in controller hooks** (D209): `useName.ts` beside its component,
  `controller(function useName(…) { … })`; a canvas entry shows a screen over fake data with
  `<Fakes>`. The rules are in [app-structure.md](app-structure.md).
