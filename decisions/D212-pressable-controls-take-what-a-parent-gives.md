---
id: D212
title: Pressable controls take what a parent injects through one context; the one spread in the library
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D94]
specs:
  - specs/13-app-framework.md
---

# D212: Pressable controls take what a parent injects through one context; the one spread in the library

Every pressable control of the component library reads a standard pressable context, through
which a parent (a menu for its trigger, and anything else later) gives it what it needs to carry:
the press that opens a popup, whether that is open, the popup's kind, its key. A menu's trigger
is then an ordinary button, and app code spreads nothing. The one spread left is inside the
library: a control's own element takes what the `usePressable` hook returned.

**Status:** decided on 2026-12-21 by the owner. Built in task T161 (branch `kit/t161-pressable`).

## Context

D94 (2026-12-18) forbids spreading props in components: a spread is an untyped hole in a
component's interface. When every component had been converted to D94's structure, two spreads
were left, and the owner was asked about them with the real code of each (task T161).

- **Spread A**, written by app code: a menu handed its trigger a bag of props through a render
  prop, and the app had to spread it onto its button:
  `trigger={(props) => <Button {...props}>Edit</Button>}`. Forget the spread and the menu never
  opens.
- **Spread B**, inside the library only: every pressable control (button, icon button, checkbox,
  joined member) built its accessibility and press props with one helper, `pressable()`, and
  spread the result onto its own element. Without the spread each control would list about ten
  props by hand, and a prop added to the helper would have to be added in each control.

## Options put to the owner

1. Change A to a hook, `useMenuTrigger()`, that the library's buttons read by themselves; keep B
   inside the library (the coordinator's recommendation).
2. Change A to the hook, and remove B too: each control lists the props by name.
3. Leave both as they are.
4. Something else, written by the owner.

## The decision, in the owner's words

The owner chose the fourth, on 2026-12-21:

> Could we build a standard "pressable context" that menus use (but that could be used for other
> things) and we replace pressable with a usePressable. This way we only keep the B spread, and
> all the core components by default support a parent wanting to inject things.

So:

- one context, not one made for menus: a menu uses it, and any other parent may;
- the `pressable()` helper becomes a hook, `usePressable`, that reads the context;
- spread B stays; spread A goes;
- every core component supports a parent injecting things, by default.

## As built

The context's shape, the merge and the scope are the implementing agent's design, and the
`Pressable` element below is the desktop coordinator's; both were accepted by the coordinator
within the owner's words above, and neither was put to the owner.

- `PressableContext` carries what a parent gives: an open state, the popup's kind, a key, a
  disabled state, a press and a held pointer to follow. Never a name, a role or a look.
- `usePressable(input)` returns the props of the control's own element, the parent's merged in:
  the control's own press runs, then the parent's (the same for a held pointer: the implementing
  agent's reason, not the owner's, is that the control's handler is what the app wrote for that
  control, and runs before the parent changes the state around it, a menu opening); disabled by
  either, neither runs; open by either; the popup's kind and the key are the parent's, since they
  describe the relationship and the parent places its popup by the key; the name, the role,
  pressed, default and cancel are the control's own.
- The first pressable control below the context takes it and provides nothing to its children,
  so it reaches one control, not every button inside it. A group of options (radio buttons,
  segments) provides nothing to its options.
- Button, IconButton, the joined member, Checkbox, Switch, the radio group's options, the
  segmented control's segments, Select's trigger and `Pressable` take it; Link passes the hook's
  result by name, since it is a run of text, not a view. The window's own buttons and a field's
  clear button are left out (parts that are not focusable and that no app places), and so are the
  rows of lists, tables, sidebars and menus (items of a collection, with a focus of their own).
- Menu and CommandMenu take their trigger as an element (`trigger={<Button>Edit</Button>}`);
  MenuBar and CommandMenuBar take a title as `title={(m) => <Button>{m.title}</Button>}`.
- App code that draws an element of its own that presses starts from a library element,
  `Pressable`, given its look the usual way (`const DockTile = tiwi(Pressable)`…``); the element
  holds the one spread, so app code neither spreads nor lists the hook's props, and a prop added
  to the hook later reaches every such element. The coordinator's reasons: it is the same pattern
  as an arranging element starting from `Row` or `Column`, and it keeps both rules whole.
  `usePressable` is exported for an element that cannot be a `Pressable` (one that is not a view).
- The structure check accepts the spread of the hook's result in the library's packages only.

## Why

The owner's reasons are in the quote: keep only spread B, and have every core component support
a parent injecting things by default.

## Costs and consequences accepted

- The spread stays inside the library: each control's element takes a set of props by a spread,
  checked by type (`PressableHost`) and by the structure check.
- A context read in every pressable control, and a provider in each for its children.
- A trigger must be one control: two controls side by side inside one trigger would both take
  what the menu gives.
- `Pressable` takes a fixed set of props of its own (a name, a role, disabled, open, the popup's
  kind, selected, focusable, keys, a style, the handlers); an app element that needs another view
  prop waits for it to be added there.
- A `Pressable` that also arranges its children writes `Row`'s or `Column`'s classes itself.

## What stays open

- Tooltip, Popover and ContextMenu give nothing to their children today; whether any of them
  should use the context is not decided.
- The Rust interface's menu trigger, as proposed in the code examples
  (`.trigger(|props| Button::new("Edit").opens(props))`), has not been brought to this shape.

## Links

- [D94](D094-one-structure-for-every-component.md), which this refines.
- `kit/docs/component-style.md`, "Props"; `kit/packages/components/src/usePressable.ts` and `pressable.tsx`.
- [specs/13-app-framework.md](../specs/13-app-framework.md), section 7; task T161.
