# Review checklist for components and apps

For a reviewer of any new component, app or canvas entry in `kit/`, and for its author before
asking for review. Each line is a rule that is already written down somewhere, stated so that it
can be answered yes or no, with a link to where it is explained; nothing here is a new rule. A
"no" sends the change back, unless the line's source names an exception that covers it. Where the
source and this page differ, the source is right and this page is fixed.

The owner asked for it on 2026-12-21 (T161): "Let's also make sure to write good guidelines for
everything in docs so that agents can in the future review new additions against these."

Marked **(check)**: a check in `yarn test` answers the line for every file, so a green run is the
answer (see [What the checks cover](#what-the-checks-cover)).

## Where things go

1. A library component is in `packages/components/src/<name>.tsx`, exported from `src/index.ts`, listed in the package's README, with its entries beside it. [README](../README.md#where-things-go)
2. An app is in `apps/<name>`, and scripts only it uses are in its `dev/`. [README](../README.md#where-things-go)
3. Code that only an entry or a check uses is outside `src/`; unit tests are in `test/*.test.mjs`. [README](../README.md#where-things-go)
4. Another package is imported by its name and `exports`, never by a relative path into it. [README](../README.md#where-things-go)
5. Nothing a developer writes names the renderer or one of its types; props say what they mean. [spec 13](../../specs/13-app-framework.md#2-the-standing-rule)
6. Every name a developer writes against is in American spelling. **(check)** [README](../README.md#decisions-that-bind-this-code)
70. A check that needs our compositor, when it is written or changed, starts it with `tests/lib/compositor.py`'s `start`, not with a command line of its own. [README](../README.md#where-things-go)

## A component file

7. Its sections are `// Props.`, `// Style.`, `// Component.` in that order (Types and Constants before), each declaration in its own. **(check)** [component-style](component-style.md#the-structure)
8. The component is `const Name: FC<NameProps> = props => { const { … } = props; … }`. **(check)** [component-style](component-style.md#the-structure)
9. Declarations run top-down: everything is declared above its use. [component-style](component-style.md#the-structure)
10. One component a file, the file named after it in lower camel case; parts are prefixed exports, never static properties. **(check)** [component-style](component-style.md#files-and-parts)
11. No helper, wrapper, local or file used once unless it names something not obvious; JSX is returned in place. [component-style](component-style.md#files-and-parts)
12. A leaf (row, cell, bubble) takes data and handlers and imports no commands, services, controllers or app state. [component-style](component-style.md#files-and-parts)
13. It matches its nearest sibling in naming, order and styling; a rename is finished in one change. [component-style](component-style.md#files-and-parts)
14. Braces on every `if`, `else`, `for`, `while`; `map`, `filter`, `flatMap` rather than loops. [component-style](component-style.md#files-and-parts)
15. A Rust component has the same three parts, its style one `tiwi!` block. [component-style](component-style.md#in-rust)

## Props

16. Props are an interface `NameProps` of `readonly` fields, required unless a call site truly has nothing to pass (booleans may be optional). [component-style](component-style.md#props)
17. Every boolean prop, local, parameter and field is a predicate (`isOpen`, `hasSubmenu`). **(check, for props)** [component-style](component-style.md#props)
18. Values come before handlers, general before specific; call sites follow the interface's order with `key` first. [component-style](component-style.md#props)
19. `undefined`, not `null`, for an absent value. [component-style](component-style.md#props)
20. A starting value the component then keeps is `default…`; a starting boolean is `isInitially…`. [component-style](component-style.md#props)
21. No spreading of props; the one exception is a library control's own element taking what `usePressable` returned. **(check)** [component-style](component-style.md#props)
22. What a parent gives a pressable control (a menu's trigger, a menu bar's title) goes through `PressableContext`; a trigger is one pressable control given as an element; an app's own pressable element starts from `Pressable`. [component-style](component-style.md#props)
23. A wrapper names its own props and maps them; it does not re-export the wrapped component's. [component-style](component-style.md#props)

## Style

24. Every element's look is a named Tiwi component in the Style section; no class strings in JSX, `className` only for one adjustment on another module's component. **(check)** [component-style](component-style.md#style)
25. One utility a line in a template; variants last, as `$` props whose keys are style words. **(check)** [component-style](component-style.md#style)
26. An arranging element starts from `Row` or `Column`. [component-style](component-style.md#style)
27. Inline `style` only for values computed at run time; no style piece exported. [component-style](component-style.md#style)
28. Classes say start and end, never left and right. **(check, in the components)** [style README](../packages/style/README.md) and [spec 13](../../specs/13-app-framework.md#1-what-is-decided)
29. Every color, layer and duration is a token; fills, lines and text are black or white at an opacity, never a fixed gray. Words are never in the accent. **(check, for text: a named color, and not the accent)** [tokens](../design/tokens.md#text), [design](../design/README.md#principles-we-can-infer)
30. Every rounded shape sets `corner-continuous`, true circles aside. **(check, in the components)** [design](../design/README.md#decided-by-the-owner-2026-12-15-d62-and-d63)
31. Controls take their height, radius, text and padding from the one control scale. **(check, in the components)** [design](../design/README.md#decided-by-the-owner-2026-12-15-d62-and-d63)
32. Letter spacing is never set and text is never upper-cased; figures are tabular only in columns of numbers. [tokens](../design/tokens.md#scale), [design](../design/README.md#decided-by-the-owner-2026-12-15-d62-and-d63)

## Behavior

33. It behaves as the classic macOS interface guidelines say (before Liquid Glass): usability before effect. [design](../design/README.md#decided-by-the-owner-2026-12-15-d62-and-d63)
34. No control and no row changes under the pointer; nothing appears only on hover. **(check)** [design](../design/README.md#decided-by-the-owner-2026-12-15-d62-and-d63)
35. A press changes the fill (and the ink where the design says so), never the size or the place, and is not animated. [components README](../packages/components/README.md#states)
36. Nothing animates in unless it asks to: an element, a list row, an open menu is whole in its first frame. What does move takes the standard motion; a menu fades as it closes, and a popover comes and goes with Appear. [motion](motion.md), [overlays](overlays.md#leaving), [lists](lists.md#motion)
37. Focus uses the one ring, from the keyboard only (text inputs aside); only a list, a table or a sidebar turns it off. **(check, in the components, but for "the keyboard only")** [design](../design/README.md#decided-by-the-owner-2026-12-15-d62-and-d63)
38. Tab reaches every control but the window controls and a field's accessories. [design](../design/README.md#decided-by-the-owner-2026-12-15-d62-and-d63)
39. A control keeps the arrow; another shape (`cursor-*`) is for text, resizing, dragging and the like, never for hover feedback. [tokens](../design/tokens.md#cursor-selection-and-focus)
40. An icon-only control has a label, its accessible name and its tooltip; an icon is otherwise decorative. [design](../design/README.md#principles-we-can-infer), [components](../design/components.md#03-icon)
41. A dialog is modal and controlled, traps focus, and puts Cancel before OK; an overlay never closes itself. **Cancel is never the default or the main button**, in a dialog or a row of buttons drawn by hand; a dialog whose main button loses something says `loss`: "chosen" when the person asked for it by name, "warned" when they did not. **(check:** `test/dialog-buttons.test.mjs`, that no source has a button both `isCancel` and `isDefault`**)** [components](../design/components.md#13-dialog), [overlays](overlays.md#what-the-components-need)
42. A switch applies at once; a checkbox is in a form that is submitted. [design](../design/README.md#decided-by-the-owner-2026-12-15-d62-and-d63)

## Text

43. The library shows no fixed text: its words are messages, each a `t` at its use. **(check:** the build's unwrapped-text check, an error in the library, and `pseudo-entries`**)** [component-style](component-style.md#text) An app's text is written localized: `<Tr>`, `` t`…` ``, `` t.string`…` ``, `plural`, no table of strings and no English put together by hand. **(check:** the Tasks app's pseudo-language run, `pseudo.every-text-bracketed`**)** [component-style](component-style.md#text)
44. Buttons and settings are in title case; a button's label is one line and may truncate, never wrap. [design](../design/README.md#decided-by-the-owner-2026-12-15-d62-and-d63), [components](../design/components.md#2-button)
45. Text in the chrome is not selectable unless the design opts it in. [components](../design/components.md#02-text)

## App logic

46. Everything that reaches outside the screen (data, writes, commands' effects, operations in flight) is in a controller hook declared with `controller()`. [app-structure](app-structure.md#the-rule)
47. The component calls its controller directly; the controller is not a prop. [app-structure](app-structure.md#the-rule)
48. A controller returns one `…Controller` object of values then handlers, with no JSX and no words. [app-structure](app-structure.md#the-rule)
49. A controller is `export const useName = controller(function useName(…) { … })`, alone in `useName.ts` beside its component. **(check)** [app-structure](app-structure.md#naming-and-files)
50. UI state (selection, typing, open, filter, layout, wording) is in the component, not the controller. [app-structure](app-structure.md#what-goes-where)
51. A new app component does not import `@rouge-kit/live-query`. [app-structure](app-structure.md#how-it-meets-the-other-rules)
52. A writer that changes something outside comes from the app's root, so the canvas cannot write. [app-structure](app-structure.md#how-fakes-are-supplied)
53. A long or user-data list is a `TemplateList` (from `List`, `Table` or `Sidebar` where they fit); its data is there before it mounts, with no placeholder rows, and changes in one update. [lists](lists.md#choosing-a-list), [lists](lists.md#no-asynchronous-loading-the-rule-for-apps)
54. A scrolling element sets a scroll-bar inset only for corners a frame draws round it. [scrolling](scrolling.md#insets)

## Commands

55. A command's id is lower case and dotted, of two parts or more, camelCase inside a part (`file.newFolder`), with a title; a role is camelCase too (the type checker and `command()` refuse another spelling). [commands](commands.md#ids)
56. Every command has a shortcut entry, `"none"` for one with an input. [commands](commands.md#what-a-developer-writes-tsx)
57. A command that cannot run is drawn disabled, never hidden. [commands](commands.md#resolution)
58. A control of the app's own reads a command through `useCommand`. [commands](commands.md#controls-and-menus)
59. Panels of one window that each handle the same command (Delete, Select All, Copy) are each a focus scope (`CommandScope isFocusScope`), and the window gives the panel it starts in the focus at start (`shouldAutoFocus`); no two enabled handlers for one command at one depth. [commands](commands.md#focus-scopes)

## Canvas entries

60. Every component has entries for each variant, size and state, in light and dark, in a `*.canvas.tsx` beside it. [components README](../packages/components/README.md)
61. An entry is in the first top-level group that fits, as `Group/Subgroup`; a component's subgroup is named after it; fixtures for checks are in Lab and `hidden`. [canvas](../apps/canvas/README.md#where-an-entry-goes)
62. Titles are in sentence case; "(compare)" only while the owner's question is open. [canvas](../apps/canvas/README.md#where-an-entry-goes)
63. What moves on purpose is declared in `moving`; the entry's first frame is its settled picture. [canvas](../apps/canvas/README.md#write-an-entry), [spec 13](../../specs/13-app-framework.md#1-what-is-decided)
64. A state its data can reach is shown over a fixture database; a fake is for what it cannot (`<Fakes>`). [app-structure](app-structure.md#how-fakes-are-supplied)
65. Fake data is made up: roles, not names. [app-structure](app-structure.md#how-fakes-are-supplied)

## For the apps

66. A change that someone writing an app must act on, or would want to use (a prop, a control's behavior, the template, the commands, the lock file), has its entry, a file of its own in `changes/`, in the same commit. [changes](changes.md)

## Shell pieces

67. A piece reads the compositor's feed only if it declares `readsShellFeed`, and only through `shellFeed()`, never from the environment. [shell-surfaces](shell-surfaces.md#the-compositors-feed)
68. A piece that runs in the main thread (`KIT_THREAD=interface`, `--single`) starts no program before its surface is shown. [shell-surfaces](shell-surfaces.md#what-a-piece-hands-its-children)

## Windows

69. A window's loading state (`isLoading`) draws the window's frame and what is known (a title, a sidebar, a placeholder), never an empty window. [app-structure](app-structure.md#when-the-window-is-first-shown)

## Files a person keeps

70. A file is saved as a new file beside it, synced, then renamed over the old one, so that a save that fails leaves the old one as it was. Never by GLib's `g_file_replace` or `g_file_replace_contents`: on a full disk they can leave the file empty (T2479). `g_file_set_contents` keeps the old one.

## What the checks cover

- `packages/components/test/component-structure.test.mjs` (`component-structure.mjs` states each
  rule exactly) answers lines 7, 8, 10, 17 (props only), 21, 24, 25 and 49 for every `.tsx` file
  and every controller of `kit/`, its measured exceptions named in the file.
- `packages/components/test/style-rules.test.mjs` answers 28, 30, 31, 37 (the one ring, and no
  ring turned off outside the lists) and 43 for the library's components, and 34 for the
  components and the apps.
- `packages/components/test/spelling.test.mjs` answers 6 for exported names.
- `packages/components/test/motion-one-offs.test.mjs` answers 29 for durations and curves, in `kit/`
  and `apps/`: a component names a purpose of the standard motion ([motion](motion.md)), and what
  keeps a curve of its own is listed there with the reason.
- The style compiler fails the build on a class it cannot draw exactly, a class with no effect,
  and the variants and motion classes [the style README](../packages/style/README.md) calls errors.
- Every other line is read by the reviewer.

## What ships and is not ours

- What ships and is not ours (a dependency, a font, data, a picture, copied code) gets its line in
  `settings-notices.toml` in the same change; a crate or JavaScript package is read from its lock file, which the
  list names. **(check)** for license files, lock files and packages' licenses [notices](notices.md)

## Not written anywhere yet

Done consistently in the code, with no rule behind it in any document. Listed so that the owner or
the coordinator can make them rules or let them go; a reviewer does not send a change back for
these.

- Every pressable element has a `testID`; the library's is optional, an app's component's required.
- A part's `testID` is its component's plus a suffix (`` `${testID}-title` ``).
- An element that carries no meaning has `role="none"`; titles have `role="heading"` and notices `role="status"`.
- A file opens with a comment that says what it is and cites the design, the decision or the task behind it.
- Every field of a props interface has a `/** … */` comment.
- Relative imports carry their `.ts` or `.tsx` extension.
- Constants are `UPPER_SNAKE_CASE`.
- An icon in app code is given its size; in a control, the control's size reaches it through `IconContext`.
- A composite element (a row, a status line) has an `aria-label` that sums it up. One with a title and more is named by the title, with the rest in `aria-description` ([component-style.md](component-style.md), "Names and descriptions").

## Where the documents disagree

Found while gathering this page, for whoever owns each document:

- A text input's focus: the components README and `design/components.md` (section 7) say the
  border shows it with no ring; `design/tokens.md` and the owner's decisions in
  `design/README.md` say fields show the ring and the border does not change.
- `design/components.md` predates the owner's decisions of 2026-12-15 on hover, motion and sizes;
  `design/README.md` says its decisions win.
- `null`: component-style.md says `undefined`; the Tasks app still writes `null` in many places,
  and the rows it reads from SQLite carry SQLite's `null`.
