# Component inventory

Every component of the library: whether it is in the first set or later, whether it is built (**Built** names its file in `packages/components/src`, as of 2026-12-18), how often the reference app uses it, the core primitives it needs from our framework, and whether the reference has it at all. Details of each reference component are in [components.md](components.md).

**Uses** is a rough count of places in the reference app's own code (outside its core component folder) that render the component, from a search of its source on 2026-12-15. It says which components and variants matter, not more.

**Core primitives**, as named here:

| Primitive | What it is |
| --- | --- |
| focus | Focus scopes: trap, roving highlight, typeahead, restoration, focus-visible |
| popup | Anchored positioning: side, alignment, offset, flip, shift, collision padding, anchor hidden, available size |
| overlay | The overlay layer per window, dismissal (outside press, Escape), modality, inert background |
| text | Text editing: fields, multi-line, input methods, caret, placeholder, auto-grow |
| scroll | The scroll element: bars, bounce, chaining, edge fades, scroll-linked values |
| vlist | A virtual list |
| dnd | Drag and drop, within the app and from other apps |
| image | The image element |
| icon | The icon element (vector glyphs) |
| rich | Rich text (spans, links, inline code) |
| presence | Animation presence: enter and exit transitions, retention until the exit ends |
| states | Component states as paint states: open, checked, selected, highlighted, invalid |
| commands | Commands and keyboard shortcuts as a framework service |
| window | Window chrome: drag regions, title bar, traffic lights or our own controls, materials |

## First set

| Component | Set | Uses | Core primitives | In reference | Built |
| --- | --- | --- | --- | --- | --- |
| Row and Column | first | about 145 (extended) | none | yes | `row.tsx`, `column.tsx` |
| Icon | first | everywhere | icon | yes (an external icon set) | `icon.tsx` |
| Button | first | 40, plus 3 bound to commands | states, focus | yes | `button.tsx` |
| Button group, toolbar group | first | 7 | none | yes | `buttonGroup.tsx`, `toolbarGroup.tsx` |
| Icon button | first | 35, plus 14 bound to commands | states, focus, icon | yes | `iconButton.tsx` |
| Copy button (icon button pattern) | first | 4 | clipboard (a platform service) | yes | no |
| Tooltip | first | 9 direct; every icon button, select and command button | popup, overlay | yes | `tooltip.tsx` |
| Overflow label with tooltip | first | 3 | popup, overlay, text measurement | yes | no |
| Keyboard shortcut (text and key caps) | first | inside every command control and menu item | commands | yes | `shortcut.tsx` |
| Command button, command icon button | first | 17 | commands, popup | yes | no |
| Text input | first | 9, plus 1 with a validation tooltip | text, focus | yes | `textInput.tsx` |
| Text area | first | 3 | text, scroll | yes | `textArea.tsx` |
| Switch | first | 4 | states, focus, motion (a timed overshoot curve) | yes | `switch.tsx` |
| Popup surface | first | under every menu and select | popup, overlay, scroll, focus | yes | `menuList.tsx`, `popover.tsx` |
| Menu (trigger, items, group, item, command item) | first | 10 menus, 28 items | popup, overlay, focus, states, commands | yes | `menus.tsx` (no command items) |
| Select (trigger, group, item) | first | 6 selects, 7 item lists | popup, overlay, focus, states | yes | `select.tsx` |
| Dialog (and wide, bare; title, description, body, error, actions) | first | 16; 12 with OK and Cancel | overlay, focus, presence, commands | yes | `dialog.tsx` |
| Collapsible | first | 2 | states, presence | yes | no |
| Text link | first | 6 | rich | yes | no |
| Banner | first | 3 | none (per-side borders) | yes (one tone) | no |
| Card (action card) | first | 3 | container queries | yes | no |
| Empty state | first | 3 | live regions | yes | no |
| Spinner | first | 13 | loops | yes | no |
| Image with preview | first | 1 | image | yes | no |
| Image preview dialog | first | 3 | overlay, image, presence | yes | no |
| File drop zone | first | 3 | dnd | yes | no |

## Later

From the reference's feature code (generic patterns not in its core folder):

| Component | Set | Uses | Core primitives | In reference | Built |
| --- | --- | --- | --- | --- | --- |
| Popover (floating panel) | later; early candidate | 3 | popup, overlay, presence | outside its core | `popover.tsx` |
| Combobox (search field over a list) | later | 3 | text, popup, vlist, focus | outside its core | no |
| Option list / toggle group | later | 1 | focus, states | outside its core | no |
| Toolbar | later | several panels | window (materials) | outside its core | `toolbar.tsx` |
| Tab bar | later | 1 | scroll, focus, dnd (reordering) | outside its core | no |
| Scroll edge fade and glaze | later | about 70 | scroll (scroll-linked values) | as global styles | no |
| Loading shimmer, activity dots | later | 13 | loops | as global styles | no |
| Relative timestamp | later | 1 | none (formatting) | yes, not visual | no |

Not in the reference, needed by a desktop platform's library:

| Component | Set | Core primitives | In reference | Built |
| --- | --- | --- | --- | --- |
| Menu separator | later; small, do with the menu | none | no | `menuList.tsx` |
| Submenu | later; with the menu | popup, overlay, focus (hover intent with a safe triangle) | no | `menuList.tsx` |
| Checkbox and radio menu items | later; with the menu | states | no | partly: checked items (`menuList.tsx`) |
| Context menu | later; high | popup, overlay, focus | no (uses the native one) | `contextMenu.tsx` |
| Menu bar and app menu | later | window, commands | no (native) | partly: the menu bar drawn in the window (`menuBar.tsx`); no app menu |
| Checkbox | later; high | states, focus | no | `checkbox.tsx` |
| Radio group | later; high | states, focus | no | `radioGroup.tsx` |
| Slider | later | states, focus, dnd (dragging) | no | `slider.tsx` |
| Segmented control | later | states, focus | no | `segmentedControl.tsx` |
| Tabs | later | focus, states | no (only a tab bar) | no |
| List (selectable rows) | later; high | vlist, focus, states, dnd | no (built ad hoc) | `list.tsx` |
| Table (columns, sorting, resizing) | later | vlist, focus, dnd | no | `table.tsx` (no resizing or reordering) |
| Tree | later | vlist, focus | no | no |
| Scroll area (styled bars) | later | scroll | no (bars hidden or native) | no |
| Toast and notifications | later | overlay, presence | no | no |
| Progress bar and ring | later | none | no | no |
| Badge and status dot | later | none | no (used ad hoc) | partly: a count in a list row (`list.tsx`) |
| Avatar | later | image | no | partly: initials in a list row (`list.tsx`) |
| Number field, stepper | later | text, focus | no | no |
| Animated number (digits that roll when the value changes) | later; D201, the one lively piece agreed | presence (the roll, and how removed children leave) | no | `animatedNumber.tsx` |
| Blur cross-fade (content that changes in place) | later; asked by the owner 2026-12-21 (T318) | presence (enter and exit fades with a blur) | no | `crossFade.tsx` |
| Search field (with clear button) | later | text | no (text input only) | `searchField.tsx` |
| Date and time pickers | later | popup, focus | no | no |
| Colour picker | later | popup, dnd | no | no |
| Form field (label, help, error) | later | none | no (labels are the caller's) | no |
| Alert dialog (destructive confirmation) | later | overlay, focus | partly (dialog with OK and Cancel) | no |
| Sheet and side panel | later | overlay, presence | no | no |
| Split view and resize handle | later | dnd | outside its core | `splitView.tsx` |
| Window frame and title bar | later; for the shell and our apps | window | no (platform title bar) | `windowFrame.tsx`, `windowContent.tsx` |
| Sidebar (navigation) | later | window (materials), focus | outside its core | `sidebar.tsx` |
| Status bar | later | none | no | no |
| Rich text view, Markdown | later | rich, image | outside its core | no |
| Code view | later | rich, scroll | outside its core | no |

## Left out as product-specific

Taken neither as components nor as patterns: a status icon tied to the reference product's external service (with its state rules), the hover dock of actions on an attachment, the reference's command catalogue and its default shortcuts (the command mechanism is generic and is listed as a core service), product wording in empty states, its code-highlighting colours, the styles of its domain-specific content views, an onboarding flow's step transitions (kept only as the generic cross-fade in tokens.md), and a domain-specific picker (kept only as the generic combobox pattern).
