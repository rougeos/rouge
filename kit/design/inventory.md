# Component inventory

Every component of the library: whether it is in the first set or later, how often the reference app uses it, the core primitives it needs from our framework, and whether the reference has it at all. Details of each reference component are in [components.md](components.md).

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

| Component | Set | Uses | Core primitives | In reference |
| --- | --- | --- | --- | --- |
| Row and Column | first | about 145 (extended) | none | yes |
| Icon | first | everywhere | icon | yes (an external icon set) |
| Button | first | 40, plus 3 bound to commands | states, focus | yes |
| Button group, toolbar group | first | 7 | none | yes |
| Icon button | first | 35, plus 14 bound to commands | states, focus, icon | yes |
| Copy button (icon button pattern) | first | 4 | clipboard (a platform service) | yes |
| Tooltip | first | 9 direct; every icon button, select and command button | popup, overlay | yes |
| Overflow label with tooltip | first | 3 | popup, overlay, text measurement | yes |
| Keyboard shortcut (text and key caps) | first | inside every command control and menu item | commands | yes |
| Command button, command icon button | first | 17 | commands, popup | yes |
| Text input | first | 9, plus 1 with a validation tooltip | text, focus | yes |
| Text area | first | 3 | text, scroll | yes |
| Switch | first | 4 | states, focus, presence (spring) | yes |
| Popup surface | first | under every menu and select | popup, overlay, scroll, focus | yes |
| Menu (trigger, items, group, item, command item) | first | 10 menus, 28 items | popup, overlay, focus, states, commands | yes |
| Select (trigger, group, item) | first | 6 selects, 7 item lists | popup, overlay, focus, states | yes |
| Dialog (and wide, bare; title, description, body, error, actions) | first | 16; 12 with OK and Cancel | overlay, focus, presence, commands | yes |
| Collapsible | first | 2 | states, presence | yes |
| Text link | first | 6 | rich | yes |
| Banner | first | 3 | none (per-side borders) | yes (one tone) |
| Card (action card) | first | 3 | container queries | yes |
| Empty state | first | 3 | live regions | yes |
| Spinner | first | 13 | loops | yes |
| Image with preview | first | 1 | image | yes |
| Image preview dialog | first | 3 | overlay, image, presence | yes |
| File drop zone | first | 3 | dnd | yes |

## Later

From the reference's feature code (generic patterns not in its core folder):

| Component | Set | Uses | Core primitives | In reference |
| --- | --- | --- | --- | --- |
| Popover (floating panel) | later; early candidate | 3 | popup, overlay, presence | outside its core |
| Combobox (search field over a list) | later | 3 | text, popup, vlist, focus | outside its core |
| Option list / toggle group | later | 1 | focus, states | outside its core |
| Toolbar | later | several panels | window (materials) | outside its core |
| Tab bar | later | 1 | scroll, focus, dnd (reordering) | outside its core |
| Scroll edge fade and glaze | later | about 70 | scroll (scroll-linked values) | as global styles |
| Loading shimmer, activity dots | later | 13 | loops | as global styles |
| Relative timestamp | later | 1 | none (formatting) | yes, not visual |

Not in the reference, needed by a desktop platform's library:

| Component | Set | Core primitives | In reference |
| --- | --- | --- | --- |
| Menu separator | later; small, do with the menu | none | no |
| Submenu | later; with the menu | popup, overlay, focus (hover intent with a safe triangle) | no |
| Checkbox and radio menu items | later; with the menu | states | no |
| Context menu | later; high | popup, overlay, focus | no (uses the native one) |
| Menu bar and app menu | later | window, commands | no (native) |
| Checkbox | later; high | states, focus | no |
| Radio group | later; high | states, focus | no |
| Slider | later | states, focus, dnd (dragging) | no |
| Segmented control | later | states, focus | no |
| Tabs | later | focus, states | no (only a tab bar) |
| List (selectable rows) | later; high | vlist, focus, states, dnd | no (built ad hoc) |
| Table (columns, sorting, resizing) | later | vlist, focus, dnd | no |
| Tree | later | vlist, focus | no |
| Scroll area (styled bars) | later | scroll | no (bars hidden or native) |
| Toast and notifications | later | overlay, presence | no |
| Progress bar and ring | later | none | no |
| Badge and status dot | later | none | no (used ad hoc) |
| Avatar | later | image | no |
| Number field, stepper | later | text, focus | no |
| Search field (with clear button) | later | text | no (text input only) |
| Date and time pickers | later | popup, focus | no |
| Colour picker | later | popup, dnd | no |
| Form field (label, help, error) | later | none | no (labels are the caller's) |
| Alert dialog (destructive confirmation) | later | overlay, focus | partly (dialog with OK and Cancel) |
| Sheet and side panel | later | overlay, presence | no |
| Split view and resize handle | later | dnd | outside its core |
| Window frame and title bar | later; for the shell and our apps | window | no (platform title bar) |
| Sidebar (navigation) | later | window (materials), focus | outside its core |
| Status bar | later | none | no |
| Rich text view, Markdown | later | rich, image | outside its core |
| Code view | later | rich, scroll | outside its core |

## Left out as product-specific

Taken neither as components nor as patterns: a status icon tied to the reference product's external service (with its state rules), the hover dock of actions on an attachment, the reference's command catalogue and its default shortcuts (the command mechanism is generic and is listed as a core service), product wording in empty states, its code-highlighting colours, the styles of its domain-specific content views, an onboarding flow's step transitions (kept only as the generic cross-fade in tokens.md), and a domain-specific picker (kept only as the generic combobox pattern).
