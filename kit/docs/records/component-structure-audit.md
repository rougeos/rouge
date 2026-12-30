# The component structure: where the code stood, and the plan to convert it

The owner decided on 2026-12-18 that every component in `kit/` is written to one structure
(D94, `kit/docs/component-style.md`). This record is the audit of the code against those rules,
taken the same day from `main` at 6f066d74, and the plan of the conversion, task T161.

## How the audit was taken

`packages/components/test/component-structure.mjs` parses every `.tsx` file of `kit/` (outside
dependencies and build output) with the parser the style compiler already uses, `oxc-parser`, and
judges it against the rules a machine can judge; the exact rules are written at the top of that
file. Run from `kit/` with `node packages/components/test/component-structure.mjs`, it prints the
table below. The same module is the check in the unit job (`component-structure.test.mjs`): a file
that breaks a rule fails it unless it is on the list of files not converted yet, and a listed file
that passes fails it too, so the list only shrinks.

(The TypeScript compiler the repository pins is version 7, the native one, whose interface from
JavaScript is not the classic compiler interface; `oxc-parser` is already a dependency and gives
the whole TypeScript and JSX tree, so the check adds nothing.)

## The totals

121 files. Four are out of the check's scope: Tiwi's own tests (`packages/style/test`), the
fixture the two style resolvers are compared on (`tests/style-conformance`) and the renderer's
conformance apps (`tests/conformance`), which exercise class strings and odd shapes on purpose.
Of the other 117, three pass today: start files that render an app and export nothing; 114 are
on the check's list. By part of `kit/`, Tiwi's tests left out:

| Part | Files | Tiwi components | Class strings in JSX | Template lines of several classes | Bare booleans in props | Spreads | Components not in the `FC` shape | `null` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Library, `packages/components/src` (not canvas) | 17 | 130 | 51 | 226 | 48 | 8 | 30 | 216 |
| Library's canvas entries | 18 | 65 | 169 | 72 | 0 | 35 | 18 | 14 |
| `packages/react`, `packages/canvas` | 4 | 0 | 8 | 0 | 4 | 3 | 3 | 3 |
| Apps: tasks, demo, web demo | 20 | 158 | 37 | 172 | 3 | 2 | 32 | 106 |
| Prototypes | 19 | 77 | 148 | 90 | 3 | 3 | 28 | 58 |
| Canvas app and its entries | 11 | 15 | 280 | 15 | 0 | 2 | 30 | 52 |
| Code examples (`apps/canvas/examples`) | 17 | 23 | 12 | 25 | 0 | 1 | 19 | 6 |
| Test apps, benches, conformance (the last two out of scope) | 13 | 8 | 158 | 18 | 0 | 6 | 26 | 7 |

No file has the section separators yet, and none uses a static property for a part. The counts of
class strings are higher than the measure written in D94 (54 and 520) because this one counts every
`className` on a host element and every computed or multi-class `className` on a component, in every
file, canvas entries and test apps included. A component's own `className` prop passed on whole to
the styled component it adjusts (`className={className}`, the way a caller's single adjustment
reaches it) is not counted, since stage 4.

## Every file

Columns: the sections present (initials, `-` for none); Tiwi components declared; class strings in
JSX; lines of Tiwi templates holding more than one class; boolean props that are not predicates;
spreads (in JSX, or a rest taken from props; the pressable helper's spread is not counted);
static-property parts; exported components; the file's name against its component (`want x.tsx`:
the one exported component's name; `matches none`: several, none named after the file); function
components not written as `const Name: FC<Props> = props => { const { … } = props; … }`; `null`
written for an absent value (audit only: some are React's own interface, `useRef(null)`); optional
props, booleans and `children` aside, that every call site in `kit/` passes (audit only; a call
site with a spread is not counted); whether the file passes the check.

| File | Sections | Tiwi | Class strings in JSX | Lines of several classes | Bare booleans | Spreads | Static parts | Exported components | File name | Shape | `null` | Optional, always passed | Passes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `apps/canvas/entries/demo.canvas.tsx` | - | 0 | 0 | 0 | 0 | 2 | 0 | 0 | - | 0 | 0 | 0 | no |
| `apps/canvas/entries/fake-data.canvas.tsx` | - | 0 | 16 | 0 | 0 | 0 | 0 | 0 | - | 2 | 3 | 0 | no |
| `apps/canvas/entries/lists.canvas.tsx` | - | 15 | 5 | 15 | 0 | 0 | 0 | 0 | - | 2 | 0 | 0 | no |
| `apps/canvas/entries/motion.canvas.tsx` | - | 0 | 41 | 0 | 0 | 0 | 0 | 0 | - | 3 | 0 | 0 | no |
| `apps/canvas/entries/scrolling.canvas.tsx` | - | 0 | 71 | 0 | 0 | 0 | 0 | 0 | - | 5 | 0 | 0 | no |
| `apps/canvas/entries/tokens.canvas.tsx` | - | 0 | 97 | 0 | 0 | 0 | 0 | 0 | - | 6 | 1 | 0 | no |
| `apps/canvas/examples/examples.canvas.tsx` | - | 5 | 0 | 5 | 0 | 0 | 0 | 0 | - | 3 | 0 | 0 | no |
| `apps/canvas/examples/page.tsx` | - | 11 | 0 | 11 | 0 | 0 | 0 | 5 | matches none | 1 | 1 | 0 | no |
| `apps/canvas/examples/tsx/app.tsx` | - | 0 | 5 | 0 | 0 | 0 | 0 | 1 | want notesApp.tsx | 1 | 1 | 0 | no |
| `apps/canvas/examples/tsx/button.tsx` | - | 0 | 0 | 0 | 0 | 0 | 0 | 1 | want buttons.tsx | 1 | 0 | 0 | no |
| `apps/canvas/examples/tsx/dialog.tsx` | - | 0 | 0 | 0 | 0 | 0 | 0 | 1 | want deleteConfirmation.tsx | 1 | 1 | 0 | no |
| `apps/canvas/examples/tsx/icon.tsx` | - | 0 | 0 | 0 | 0 | 0 | 0 | 1 | want icons.tsx | 1 | 0 | 0 | no |
| `apps/canvas/examples/tsx/menus.tsx` | - | 0 | 1 | 0 | 0 | 1 | 0 | 1 | want editMenus.tsx | 1 | 0 | 0 | no |
| `apps/canvas/examples/tsx/segmented.tsx` | - | 0 | 0 | 0 | 0 | 0 | 0 | 1 | want layoutPicker.tsx | 1 | 0 | 0 | no |
| `apps/canvas/examples/tsx/select.tsx` | - | 0 | 0 | 0 | 0 | 0 | 0 | 1 | want sizeSelect.tsx | 1 | 0 | 0 | no |
| `apps/canvas/examples/tsx/sidebar.tsx` | - | 0 | 1 | 0 | 0 | 0 | 0 | 1 | want mailSidebar.tsx | 1 | 0 | 0 | no |
| `apps/canvas/examples/tsx/styling.tsx` | - | 3 | 1 | 5 | 0 | 0 | 0 | 4 | matches none | 1 | 0 | 0 | no |
| `apps/canvas/examples/tsx/table.tsx` | - | 0 | 1 | 0 | 0 | 0 | 0 | 1 | want documents.tsx | 1 | 0 | 0 | no |
| `apps/canvas/examples/tsx/template-list.tsx` | - | 4 | 1 | 4 | 0 | 0 | 0 | 1 | want inbox.tsx | 1 | 2 | 0 | no |
| `apps/canvas/examples/tsx/text-field.tsx` | - | 0 | 0 | 0 | 0 | 0 | 0 | 1 | want emailField.tsx | 1 | 1 | 0 | no |
| `apps/canvas/examples/tsx/toggles.tsx` | - | 0 | 0 | 0 | 0 | 0 | 0 | 1 | want notifications.tsx | 1 | 0 | 0 | no |
| `apps/canvas/examples/tsx/tooltip.tsx` | - | 0 | 0 | 0 | 0 | 0 | 0 | 1 | want tooltips.tsx | 1 | 0 | 0 | no |
| `apps/canvas/examples/tsx/window.tsx` | - | 0 | 2 | 0 | 0 | 0 | 0 | 1 | want filesWindow.tsx | 1 | 0 | 0 | no |
| `apps/canvas/src/Agent.tsx` | - | 0 | 2 | 0 | 0 | 0 | 0 | 1 | want agentCanvas.tsx | 1 | 0 | 0 | no |
| `apps/canvas/src/Canvas.tsx` | - | 0 | 28 | 0 | 0 | 0 | 0 | 1 | want canvas.tsx | 4 | 19 | 0 | no |
| `apps/canvas/src/Snapshot.tsx` | - | 0 | 3 | 0 | 0 | 0 | 0 | 1 | want snapshotCanvas.tsx | 1 | 3 | 0 | no |
| `apps/canvas/src/Stage.tsx` | - | 0 | 17 | 0 | 0 | 0 | 0 | 3 | matches none | 6 | 26 | 0 | no |
| `apps/canvas/src/main.tsx` | - | 0 | 0 | 0 | 0 | 0 | 0 | 0 | - | 0 | 0 | 0 | yes |
| `apps/demo/src/App.tsx` | - | 5 | 0 | 4 | 0 | 0 | 0 | 1 | want app.tsx | 1 | 0 | 0 | no |
| `apps/demo/src/Basics.tsx` | - | 10 | 0 | 8 | 0 | 0 | 0 | 1 | want basics.tsx | 4 | 4 | 0 | no |
| `apps/demo/src/Bench.tsx` | - | 4 | 0 | 4 | 0 | 0 | 0 | 1 | want bench.tsx | 2 | 0 | 0 | no |
| `apps/demo/src/BigList.tsx` | - | 5 | 1 | 5 | 0 | 0 | 0 | 2 | matches none | 2 | 0 | 0 | no |
| `apps/demo/src/BigListTemplate.tsx` | - | 2 | 1 | 2 | 0 | 0 | 0 | 1 | want bigListTemplate.tsx | 1 | 0 | 0 | no |
| `apps/demo/src/Motion.tsx` | - | 32 | 0 | 33 | 0 | 0 | 0 | 1 | want motion.tsx | 1 | 0 | 0 | no |
| `apps/demo/src/Tasks.tsx` | - | 14 | 1 | 14 | 0 | 0 | 0 | 1 | want tasks.tsx | 3 | 3 | 0 | no |
| `apps/demo/src/TextScreen.tsx` | - | 5 | 0 | 4 | 0 | 0 | 0 | 1 | want textScreen.tsx | 1 | 0 | 0 | no |
| `apps/demo/src/main.tsx` | - | 0 | 0 | 0 | 0 | 0 | 0 | 0 | - | 0 | 0 | 0 | yes |
| `apps/demo/src/ui.tsx` | - | 8 | 3 | 10 | 0 | 0 | 0 | 6 | matches none | 3 | 1 | 0 | no |
| `apps/prototypes/desktop/Desktop.tsx` | - | 20 | 1 | 32 | 1 | 2 | 0 | 1 | want desktop.tsx | 5 | 12 | Desktop.layout | no |
| `apps/prototypes/desktop/desktop.canvas.tsx` | - | 5 | 3 | 5 | 0 | 0 | 0 | 0 | - | 0 | 0 | 0 | no |
| `apps/prototypes/desktop/screen-corners.tsx` | - | 2 | 0 | 2 | 0 | 0 | 0 | 1 | want screenMask.tsx | 1 | 0 | 0 | no |
| `apps/prototypes/files/Files.tsx` | - | 8 | 2 | 9 | 1 | 1 | 0 | 1 | want files.tsx | 1 | 14 | 0 | no |
| `apps/prototypes/files/files.canvas.tsx` | - | 2 | 23 | 2 | 0 | 0 | 0 | 0 | - | 1 | 0 | 0 | no |
| `apps/prototypes/materials/blur-test.canvas.tsx` | - | 1 | 36 | 1 | 0 | 0 | 0 | 1 | want detail.tsx | 3 | 1 | 0 | no |
| `apps/prototypes/materials/corners.tsx` | - | 3 | 1 | 3 | 0 | 0 | 0 | 1 | want cornersDesktop.tsx | 1 | 0 | 0 | no |
| `apps/prototypes/materials/desktop.tsx` | - | 1 | 11 | 1 | 0 | 0 | 0 | 1 | want materialsDesktop.tsx | 1 | 6 | 0 | no |
| `apps/prototypes/materials/looks.tsx` | - | 2 | 1 | 2 | 0 | 0 | 0 | 2 | ok | 2 | 0 | 0 | no |
| `apps/prototypes/materials/material.tsx` | - | 1 | 6 | 0 | 0 | 0 | 0 | 1 | want poster.tsx | 1 | 0 | 0 | no |
| `apps/prototypes/materials/materials.canvas.tsx` | - | 6 | 39 | 6 | 0 | 0 | 0 | 1 | want menuSurface.tsx | 4 | 3 | 0 | no |
| `apps/prototypes/messages/Messages.tsx` | - | 17 | 2 | 18 | 1 | 0 | 0 | 1 | want messages.tsx | 1 | 21 | 0 | no |
| `apps/prototypes/messages/messages.canvas.tsx` | - | 2 | 6 | 2 | 0 | 0 | 0 | 0 | - | 0 | 1 | 0 | no |
| `apps/prototypes/sidebar-fade/sidebar-fade.canvas.tsx` | - | 7 | 8 | 7 | 0 | 0 | 0 | 0 | - | 3 | 0 | 0 | no |
| `apps/prototypes/test/app/corners.tsx` | - | 0 | 1 | 0 | 0 | 0 | 0 | 0 | - | 1 | 0 | 0 | no |
| `apps/prototypes/test/app/desktop.tsx` | - | 0 | 2 | 0 | 0 | 0 | 0 | 0 | - | 1 | 0 | 0 | no |
| `apps/prototypes/test/app/files.tsx` | - | 0 | 1 | 0 | 0 | 0 | 0 | 0 | - | 0 | 0 | 0 | no |
| `apps/prototypes/test/app/materials.tsx` | - | 0 | 3 | 0 | 0 | 0 | 0 | 0 | - | 1 | 0 | 0 | no |
| `apps/prototypes/test/app/messages.tsx` | - | 0 | 2 | 0 | 0 | 0 | 0 | 0 | - | 1 | 0 | 0 | no |
| `tools/tasks/src/Choice.tsx` | - | 12 | 0 | 13 | 1 | 0 | 0 | 1 | want choice.tsx | 1 | 34 | 0 | no |
| `tools/tasks/src/Details.tsx` | - | 17 | 0 | 17 | 0 | 0 | 0 | 1 | want details.tsx | 1 | 9 | Details.onAnswer | no |
| `tools/tasks/src/Markdown.tsx` | - | 10 | 1 | 18 | 0 | 0 | 0 | 1 | want markdown.tsx | 3 | 3 | 0 | no |
| `tools/tasks/src/NewTask.tsx` | - | 5 | 0 | 5 | 0 | 0 | 0 | 1 | want newTaskDialog.tsx | 1 | 14 | NewTaskDialog.onCreate | no |
| `tools/tasks/src/TaskList.tsx` | - | 15 | 2 | 20 | 1 | 0 | 0 | 1 | want taskList.tsx | 1 | 12 | 0 | no |
| `tools/tasks/src/Tasks.tsx` | - | 13 | 1 | 14 | 1 | 1 | 0 | 2 | matches none | 3 | 21 | 0 | no |
| `tools/tasks/src/main.tsx` | - | 0 | 1 | 0 | 0 | 0 | 0 | 0 | - | 1 | 1 | 0 | no |
| `tools/tasks/src/tasks.canvas.tsx` | - | 1 | 10 | 1 | 0 | 1 | 0 | 0 | - | 1 | 0 | 0 | no |
| `apps/web-demo/src/App.tsx` | - | 0 | 16 | 0 | 0 | 0 | 0 | 1 | want app.tsx | 2 | 4 | 0 | no |
| `apps/web-demo/src/main.tsx` | - | 0 | 0 | 0 | 0 | 0 | 0 | 0 | - | 0 | 0 | 0 | yes |
| `packages/canvas/src/Variants.tsx` | - | 0 | 6 | 0 | 0 | 1 | 0 | 1 | want variants.tsx | 0 | 1 | 0 | no |
| `packages/components/src/Button.canvas.tsx` | - | 1 | 6 | 1 | 0 | 13 | 0 | 0 | - | 1 | 1 | 0 | no |
| `packages/components/src/Button.tsx` | - | 6 | 3 | 24 | 9 | 2 | 0 | 5 | matches none | 4 | 5 | JoinedButtons.label | no |
| `packages/components/src/Choices.canvas.tsx` | - | 7 | 0 | 7 | 0 | 0 | 0 | 0 | - | 0 | 0 | 0 | no |
| `packages/components/src/CodeView.canvas.tsx` | - | 0 | 4 | 0 | 0 | 0 | 0 | 0 | - | 0 | 0 | 0 | no |
| `packages/components/src/CodeView.tsx` | - | 13 | 12 | 12 | 1 | 0 | 0 | 1 | want codeView.tsx | 1 | 8 | CodeView.testID | no |
| `packages/components/src/Focus.canvas.tsx` | - | 3 | 0 | 2 | 0 | 0 | 0 | 0 | - | 0 | 0 | 0 | no |
| `packages/components/src/Foundations.canvas.tsx` | - | 2 | 17 | 4 | 0 | 0 | 0 | 0 | - | 0 | 1 | 0 | no |
| `packages/components/src/Gradients.canvas.tsx` | - | 2 | 2 | 4 | 0 | 0 | 0 | 0 | - | 0 | 0 | 0 | no |
| `packages/components/src/Icon.tsx` | - | 0 | 1 | 0 | 2 | 0 | 0 | 1 | want icon.tsx | 1 | 0 | 0 | no |
| `packages/components/src/IconsAt1x.canvas.tsx` | - | 2 | 3 | 2 | 0 | 0 | 0 | 0 | - | 3 | 2 | 0 | no |
| `packages/components/src/List.tsx` | - | 20 | 4 | 44 | 2 | 0 | 0 | 1 | want list.tsx | 1 | 14 | 0 | no |
| `packages/components/src/Scale.canvas.tsx` | - | 3 | 1 | 2 | 0 | 0 | 0 | 0 | - | 1 | 0 | 0 | no |
| `packages/components/src/SearchField.tsx` | - | 0 | 0 | 0 | 1 | 0 | 0 | 1 | want searchField.tsx | 1 | 0 | 0 | no |
| `packages/components/src/Shadows.canvas.tsx` | - | 14 | 2 | 21 | 0 | 0 | 0 | 0 | - | 0 | 0 | 0 | no |
| `packages/components/src/ShareIcon.canvas.tsx` | - | 5 | 1 | 4 | 0 | 0 | 0 | 0 | - | 1 | 4 | 0 | no |
| `packages/components/src/Shortcut.tsx` | - | 0 | 5 | 0 | 0 | 0 | 0 | 1 | want shortcut.tsx | 1 | 0 | 0 | no |
| `packages/components/src/Sidebar.canvas.tsx` | - | 3 | 11 | 3 | 0 | 6 | 0 | 0 | - | 0 | 0 | 0 | no |
| `packages/components/src/Sidebar.tsx` | - | 11 | 3 | 19 | 2 | 0 | 0 | 1 | want sidebar.tsx | 1 | 23 | 0 | no |
| `packages/components/src/Slider.canvas.tsx` | - | 0 | 8 | 0 | 0 | 3 | 0 | 0 | - | 0 | 0 | 0 | no |
| `packages/components/src/Slider.tsx` | - | 8 | 0 | 8 | 3 | 0 | 0 | 1 | want slider.tsx | 1 | 23 | Slider.testID | no |
| `packages/components/src/Table.canvas.tsx` | - | 3 | 43 | 3 | 0 | 3 | 0 | 1 | want filesTable.tsx | 1 | 4 | 0 | no |
| `packages/components/src/Table.tsx` | - | 17 | 6 | 33 | 4 | 0 | 0 | 1 | want table.tsx | 0 | 19 | 0 | no |
| `packages/components/src/Toolbar.canvas.tsx` | - | 2 | 8 | 2 | 0 | 2 | 0 | 1 | want filesToolbar.tsx | 2 | 0 | 0 | no |
| `packages/components/src/Toolbar.tsx` | - | 4 | 1 | 4 | 0 | 0 | 0 | 3 | matches none | 3 | 1 | 0 | no |
| `packages/components/src/Window.canvas.tsx` | - | 7 | 19 | 7 | 0 | 0 | 0 | 0 | - | 4 | 0 | 0 | no |
| `packages/components/src/Window.tsx` | - | 8 | 7 | 15 | 2 | 0 | 0 | 2 | matches none | 2 | 6 | WindowFrame.width, WindowFrame.height | no |
| `packages/components/src/fields.canvas.tsx` | - | 6 | 17 | 5 | 0 | 3 | 0 | 0 | - | 0 | 0 | 0 | no |
| `packages/components/src/fields.tsx` | - | 5 | 1 | 13 | 8 | 0 | 0 | 2 | matches none | 2 | 3 | 0 | no |
| `packages/components/src/layout.tsx` | - | 3 | 0 | 2 | 0 | 0 | 0 | 3 | matches none | 0 | 0 | 0 | no |
| `packages/components/src/menus.tsx` | - | 16 | 2 | 17 | 3 | 1 | 0 | 4 | matches none | 5 | 102 | 0 | no |
| `packages/components/src/overlays.canvas.tsx` | - | 5 | 14 | 5 | 0 | 2 | 0 | 0 | - | 4 | 2 | 0 | no |
| `packages/components/src/overlays.tsx` | - | 9 | 1 | 11 | 4 | 0 | 0 | 3 | matches none | 3 | 7 | 0 | no |
| `packages/components/src/preview.tsx` | - | 0 | 0 | 0 | 0 | 0 | 0 | 1 | ok | 1 | 0 | 0 | no |
| `packages/components/src/toggles.canvas.tsx` | - | 0 | 13 | 0 | 0 | 3 | 0 | 0 | - | 1 | 0 | 0 | no |
| `packages/components/src/toggles.tsx` | - | 10 | 5 | 24 | 7 | 5 | 0 | 4 | matches none | 3 | 5 | 0 | no |
| `packages/components/test/app/caret.tsx` | - | 0 | 3 | 0 | 0 | 0 | 0 | 0 | - | 3 | 0 | 0 | no |
| `packages/components/test/app/desktop.tsx` | - | 0 | 9 | 0 | 0 | 0 | 0 | 0 | - | 2 | 0 | 0 | no |
| `packages/components/test/app/fade.tsx` | - | 0 | 24 | 0 | 0 | 0 | 0 | 0 | - | 1 | 0 | 0 | no |
| `packages/components/test/app/lists.tsx` | - | 0 | 18 | 0 | 0 | 0 | 0 | 0 | - | 3 | 0 | 0 | no |
| `packages/components/test/app/main.tsx` | - | 0 | 15 | 0 | 0 | 3 | 0 | 0 | - | 2 | 1 | 0 | no |
| `packages/components/test/app/menus.tsx` | - | 0 | 11 | 0 | 0 | 3 | 0 | 0 | - | 3 | 0 | 0 | no |
| `packages/components/test/app/tables.tsx` | - | 0 | 6 | 0 | 0 | 0 | 0 | 0 | - | 2 | 1 | 0 | no |
| `packages/components/test/perf/main.tsx` | - | 0 | 7 | 0 | 0 | 0 | 0 | 0 | - | 2 | 1 | 0 | no |
| `packages/react/src/TemplateList.tsx` | - | 0 | 1 | 0 | 2 | 0 | 0 | 1 | want templateList.tsx | 1 | 2 | TemplateList.className | no |
| `packages/react/src/VirtualList.tsx` | - | 0 | 1 | 0 | 1 | 0 | 0 | 1 | want virtualList.tsx | 1 | 0 | VirtualList.className, VirtualList.testID | no |
| `packages/react/src/WebView.tsx` | - | 0 | 0 | 0 | 1 | 2 | 0 | 1 | want webView.tsx | 1 | 0 | 0 | no |
| `packages/style/test/tiwi.test.tsx` | - | 1 | 3 | 10 | 0 | 2 | 0 | 0 | - | 0 | 5 | 0 | no |
| `packages/style/test/typeTests.tsx` | - | 0 | 0 | 0 | 0 | 0 | 0 | 0 | - | 0 | 0 | 0 | yes |
| `tests/bench/onepass/main.tsx` | - | 0 | 12 | 0 | 0 | 0 | 0 | 0 | - | 1 | 0 | 0 | no |
| `tests/bench/scrollref/main.tsx` | - | 0 | 7 | 0 | 0 | 0 | 0 | 0 | - | 2 | 1 | 0 | no |
| `tests/bench/threads/main.tsx` | - | 0 | 16 | 0 | 0 | 0 | 0 | 0 | - | 2 | 2 | 0 | no |
| `tests/conformance/motion/main.tsx` | - | 0 | 30 | 0 | 0 | 0 | 0 | 0 | - | 3 | 0 | 0 | no |
| `tests/style-conformance/components.tsx` | - | 8 | 0 | 18 | 0 | 0 | 0 | 0 | - | 0 | 1 | 0 | no |

## The plan

One stage a branch (`kit/t161-<n>`), one push and one review each. A stage converts its files to
the structure, renames their booleans to predicates and updates every caller in `kit/` in the same
change (the tests, test apps, canvas entries, docs and `kit/design/components.md` included), turns
class strings into named Tiwi components, writes one utility a line, renames files with `git mv`,
updates `index.ts`, and takes the files off the check's list. It is proven to change nothing: the
headless pictures of every entry in `kit/` at scale 1 and 2, light and dark, byte for byte before
and after; the behaviour parts it touches passing; `tsc` clean; and the style compiler's classes
for each converted element the same as before.

Files that other branches have in flight come last. On 2026-12-18 those are `Sidebar.tsx` (T149),
`Button.tsx` and the style resolvers (T157), `CodeView.tsx` and `apps/canvas/examples/` (T159,
T162), `apps/prototypes/messages/` (T153, T158), `SearchField.tsx` (T158),
`apps/prototypes/windows/` (T146), the shadows of `kit/design/theme.css` (T155), and the canvas
entries' grouping (T145: no `*.canvas.tsx` is moved or renamed without asking).

A rename reaches every caller, and the library's components are called from almost every part of
`kit/`, the files in flight included (the code examples call nearly all of them). A stage does not
wait for them: in a file another branch has in flight it changes only the renamed props at their
call sites, nothing else in that file, and its report lists those files (coordinator,
2026-12-18). Branches that land after a rename
and still pass the old name fail their type check on rebase, which says where.

| Stage | What | Files | Callers in flight |
| --- | --- | --- | --- |
| 1 | The check in the unit job, with the list of 114 files | `component-structure.mjs` and its test | none |
| 2 | `toggles.tsx` split into `switch.tsx`, `checkbox.tsx`, `radioGroup.tsx`, `segmentedControl.tsx`; `useControlled` into its own file (used by the toggles and the slider); each control names its own props instead of extending `PressableProps` and maps them to `pressable()`, so `Button.tsx` is not touched | toggles, its canvas file's inside, Slider's import, callers | `examples/tsx/toggles.tsx` passes `checked` |
| 3 | `fields.tsx` split into `textInput.tsx`, `textArea.tsx` | fields, callers | `SearchField.tsx` and `Messages.tsx` call them; `invalid`, `disabled`, `secure`, `clearable`, `grow`, `returnSubmits` are renamed |
| 4 | `Slider.tsx`, `Icon.tsx`, `Shortcut.tsx` to `slider.tsx`, `icon.tsx`, `shortcut.tsx` | three files, callers | `Button.tsx` and the examples use `Icon` (`filled` is renamed) |
| 5 | `layout.tsx` split into `row.tsx`, `column.tsx`, `text.tsx`; `Row` and `Column` reduced to `flex`, a direction and `min-w-0`; every `$gap` and `$align` (71 call sites on one line, more over several) moved to `tiwi(Row)` with classes, the default alignment (`items-center` for `Row`, `items-stretch` for `Column`) written where it was relied on | layout, 20 files of callers | the examples and `CodeView.canvas.tsx`: after T159 and T162 |
| 6 | `Table.tsx`, `List.tsx` | two files, callers | the examples, `Messages.tsx` |
| 7 | `Window.tsx` into `windowFrame.tsx`, `windowContent.tsx` and what it exports beside them | Window, callers | the examples, `Messages.tsx`, T146 |
| 8 | `Toolbar.tsx` into `toolbar.tsx` with its parts | Toolbar, callers | the examples, `Messages.tsx` |
| 9 | `overlays.tsx` into `tooltip.tsx`, `popover.tsx`, `dialog.tsx` | overlays, callers | the examples |
| 10 | `menus.tsx` into `menu.tsx`, `menuBar.tsx`, `contextMenu.tsx`, `select.tsx` | menus, callers | the examples |
| 11 | `preview.tsx`; `packages/react` (`TemplateList`, `VirtualList`, `WebView`) and `packages/canvas` (`Variants`) | five files, callers | |
| 12 | `Button.tsx` (with `PressableProps` renamed and the pressable helper as the owner decides) | after T157 | |
| 13 | `Sidebar.tsx`, `SearchField.tsx`, `CodeView.tsx` | after T149, T158, T159 and T162 | |
| 14 | The library's canvas entries (`*.canvas.tsx` in `packages/components/src`): their insides only; their names and grouping with T145 | 17 files | T145 |
| 15 to 20 | The apps a folder a stage: `tools/tasks`, `apps/demo`, `apps/web-demo`, `apps/canvas/src` with `apps/canvas/entries`, the prototypes (desktop, files, materials, test), then `messages`, `windows` and `apps/canvas/examples` when their branches have landed | | T153, T158, T146, T159, T162 |
| 21 | The test apps (`packages/components/test/app`, `test/perf`, `apps/*/test`) and the benches, which agents copy from | | |
| last | The list is empty: the "Not converted yet" section of `component-style.md` goes | | |

## Points the rules do not settle

Found while writing the check; none is decided here.

- **Canvas entry files** export one `entry(…)` per entry, several to a file. The check does not
  count an entry as a component, so the one-component-a-file rule leaves them alone; their names
  (`Button.canvas.tsx`) are T145's.
- **Scope** (coordinator, 2026-12-18): the test apps and the benches are converted, last; Tiwi's
  own tests, the style-conformance fixture and the conformance apps are out of the check.
- **Booleans that name a starting value**, for the owner: `defaultChecked` is a boolean and not a
  predicate. The conversion uses `isInitiallyChecked` (and `isInitiallyOpen`,
  `isInitiallyExpanded`) for now; a value that is not boolean keeps `defaultValue`. The
  alternative is to drop the uncontrolled form altogether: the rules prefer required props, and
  a component that is only ever controlled needs no starting value. The conversion does not
  remove the uncontrolled forms.
- **`null` from React's own interface** (`useRef<T>(null)` for a ref passed to an element) stays
  where React's types require it; the audit counts it all.
- **Interfaces of props not named `…Props`** (`Common` in `Icon.tsx`) are not judged by the check
  until they are renamed.
