# 12. Text input on macOS (and Windows): what the OS needs, and what each candidate does

Status: **Desk research, 2026-12-14. Nothing here was built, run or measured by us, and nothing here is decided.** It answers a question raised by D53 ([decisions/D053-native-text-controls-on-macos.md](../decisions/D053-native-text-controls-on-macos.md)): for apps built with our framework and run on macOS, "text handling must at least use the platform's native underlying controls", so that dictation, Siri and similar features find text fields. D53 left open whether a self-drawn field that implements macOS's text interfaces itself would meet the intent, and what the Windows equivalent is. This spec gives the facts for both questions and reads every candidate's macOS text code. The candidates are those of [02-desktop-environment.md](02-desktop-environment.md) section 10 and [11-ui-framework-survey.md](11-ui-framework-survey.md).

Each claim carries one of these marks:

- **(source)**: read in the project's code, with a path and line numbers, at the commit named in section 2.
- **(Apple docs)** or **(Microsoft docs)**: read in the vendor's developer documentation, with a link.
- **(issue)**: read in a public bug report or pull request. This is one user's or contributor's report, not a confirmed fact.
- **(inferred)**: our own reasoning from the facts above.

"Not verified" means we looked and could not confirm. Nothing was tested on a Mac.

## Terms used

- **Text field**: any control in which the user types text, single or multi-line.
- **NSTextField, NSTextView**: AppKit's own single-line and multi-line text controls. A single-line `NSTextField` is edited by the window's shared **field editor**, which is an `NSTextView`.
- **NSTextInputClient**: the AppKit protocol a view adopts to receive text from the system's text input: keyboard layouts, input methods, the emoji picker, dictation. The system calls the view; the view must answer questions about its text (the selection, a substring, where a range is on screen).
- **Marked text**: text an input method is still composing (for example Japanese before conversion), shown underlined. "Committing" turns it into ordinary text.
- **Input method (IME)**: software that turns keystrokes into text that needs composing, such as Chinese, Japanese or Korean input.
- **NSAccessibility text attributes**: the parts of macOS's accessibility API that describe text in a field: its value, the selected range, the string, line and screen frame of any range. VoiceOver, Voice Control and third-party tools read and change text through them.
- **Level (a), (b), (c)**: how a framework presents a text field to macOS. **(a)** a real `NSTextField` or `NSTextView`. **(b)** the framework's own view, drawn by the framework, that implements `NSTextInputClient` and the accessibility text attributes itself. **(c)** a plain drawn surface that implements neither.
- **Native-view embedding**: a framework API to place a real platform view (an `NSView`) inside its own drawn surface, at a laid-out position, clipped and scrolled with the rest.
- **Sink**: a hidden or invisible real text field that receives typed text while the framework draws the visible text elsewhere.
- **Text Services Framework (TSF)**: Windows' text input system, the counterpart of `NSTextInputClient`. **IMM32** is its older predecessor. **UI Automation (UIA)** is Windows' accessibility API; its **TextPattern** is the counterpart of the NSAccessibility text attributes.
- **RichEdit, windowless**: Windows' own text editing engine (`msftedit.dll`), used without a window of its own so that a framework can draw it into its own surface.
- **winit**: the Rust windowing library several candidates use. Its macOS view implements `NSTextInputClient` for the whole window.
- **AccessKit**: the Rust accessibility library. Its macOS adapter turns a framework's accessibility tree into NSAccessibility objects.

## 1. What macOS needs from a text field

The current release on 2026-12-14 is macOS 27; 27.2 is out and 27.3 is in beta ([release notes index](https://developer.apple.com/documentation/macos-release-notes)) (Apple docs). Method names below were checked against Apple's documentation and the macOS 27.3 SDK headers.

### 1.1 The interfaces

- **NSTextInputClient.** Apple's documentation gives two ways to make a text view: subclass `NSTextView`, or subclass `NSView` and adopt `NSTextInputClient` ([NSTextInputClient](https://developer.apple.com/documentation/appkit/nstextinputclient)) (Apple docs). The required methods are `insertText:replacementRange:`, `setMarkedText:selectedRange:replacementRange:`, `unmarkText`, `selectedRange`, `markedRange`, `hasMarkedText`, `attributedSubstringForProposedRange:actualRange:`, `validAttributesForMarkedText`, `firstRectForCharacterRange:actualRange:` and `characterIndexForPoint:`. The optional ones include `attributedString`, `windowLevel` and `drawsVerticallyForCharacterAtIndex:`. macOS 14 added `preferredTextAccessoryPlacement`, `unionRectInVisibleSelectedRange` and `documentVisibleRect`. macOS 15 added adaptive image glyphs (Genmoji). macOS 26 and 27 added nothing to the protocol (SDK headers).
- **NSTextInputContext.** Keys reach the client through `interpretKeyEvents:` or `[[self inputContext] handleEvent:]` ([NSTextInputContext](https://developer.apple.com/documentation/appkit/nstextinputcontext)) (Apple docs). macOS 14 and 15.4 added calls a view makes to report scrolling and selection changes (SDK headers).
- **NSTextInputTraits and NSTextCheckingClient.** Both exist on macOS.
  - The traits are per-field switches: autocorrection, spelling, grammar, smart quotes and dashes, text replacement, data and link detection, completion, `inlinePredictionType` (macOS 14), and `writingToolsBehavior` and `allowedWritingToolsResultOptions` (macOS 15).
  - `NSTextCheckingClient` lets `NSTextCheckingController` (macOS 10.15) run spelling and correction for a custom view ([NSTextCheckingController](https://developer.apple.com/documentation/appkit/nstextcheckingcontroller)) (Apple docs). The protocol pages are empty; the headers are the source.
- **NSTextContent.** Its `contentType` property (macOS 11) carries the AutoFill hint. Apple lists `NSTextField`, `NSSecureTextField`, `NSTextView`, `NSSearchField`, `NSComboBox` and `NSTokenField` as conforming ([NSTextContent](https://developer.apple.com/documentation/appkit/nstextcontent)) (Apple docs).
- **Writing Tools for custom views.** `NSWritingToolsCoordinator` and `NSView.writingToolsCoordinator` (macOS 15.2), with a sample, "Enhancing your custom text engine with Writing Tools" ([NSWritingToolsCoordinator](https://developer.apple.com/documentation/appkit/nswritingtoolscoordinator), [sample](https://developer.apple.com/documentation/appkit/enhancing-your-custom-text-engine-with-writing-tools)) (Apple docs).
- **System text cursor.** `NSTextInsertionIndicator` (macOS 14) is the system caret. It shows the dictation glow and the input-source indicator ([Adopting the system text cursor in custom text views](https://developer.apple.com/documentation/appkit/adopting-the-system-text-cursor-in-custom-text-views)) (Apple docs).
- **Selection.** macOS 27 adds `NSTextSelectionManager`, which gives a custom view standard click, drag, word and line selection ([NSTextSelectionManager](https://developer.apple.com/documentation/appkit/nstextselectionmanager), [macOS 27 release notes](https://developer.apple.com/documentation/macos-release-notes/macos-27-release-notes)) (Apple docs).
- **Accessibility.** A text field is an element with the role `textField` or `textArea` ([NSAccessibilityProtocol](https://developer.apple.com/documentation/appkit/nsaccessibilityprotocol), [NSAccessibilityNavigableStaticText](https://developer.apple.com/documentation/appkit/nsaccessibilitynavigablestatictext)) (Apple docs). It answers:
  - `accessibilityValue`, `accessibilityNumberOfCharacters`, `accessibilitySelectedText`, `accessibilitySelectedTextRange(s)`, `accessibilityVisibleCharacterRange` and `accessibilityInsertionPointLineNumber`;
  - per range: `accessibilityString(for:)`, `accessibilityAttributedString(for:)`, `accessibilityFrame(for:)`, `accessibilityLine(for:)`, `accessibilityRange(forLine:)`, `accessibilityRange(for:)` and `accessibilityStyleRange(for:)`.

  It also posts the value-changed and selected-text-changed notifications.
- **Services.** `validRequestorForSendType:returnType:` and the `NSServicesMenuRequestor` protocol (`writeSelectionToPasteboard:types:`, `readSelectionFromPasteboard:`) ([validRequestor](https://developer.apple.com/documentation/appkit/nsresponder/validrequestor(forsendtype:returntype:))) (Apple docs).

### 1.2 Feature by feature

- At **level (a)**, every row works with no work by the framework, apart from a property it must set where the table says so.
- At **level (c)**, none works: the system sees no text and the app receives only raw keys (inferred).
- The table says what **level (b)** must implement for each feature.

| Feature | Enough at level (b)? | What (b) must implement | Source |
|---|---|---|---|
| System dictation inserting text | Yes | `insertText:replacementRange:` and marked text. `selectedRange` must be real: one winit report says dictation drops text when it returns "not found" | [NSTextAlternatives](https://developer.apple.com/documentation/appkit/nstextalternatives) (Apple docs); [winit#4666](https://github.com/rust-windowing/winit/issues/4666) (issue); otherwise inferred |
| Dictation cursor, glow, indicator placement (macOS 14+) | With extra work | `NSTextInsertionIndicator`, `unionRectInVisibleSelectedRange`, `documentVisibleRect`, the scrolling notifications | [Adopting the system text cursor](https://developer.apple.com/documentation/appkit/adopting-the-system-text-cursor-in-custom-text-views), [AppKit 14 notes](https://developer.apple.com/documentation/macos-release-notes/appkit-release-notes-for-macos-14) (Apple docs) |
| Voice Control typing and its "select" and "correct" commands | Probably, if accessibility is complete | The input client for typing; the accessibility text attributes for selecting and correcting | No Apple developer documentation found. [zed#48285](https://github.com/zed-industries/zed/issues/48285) (issue); otherwise inferred |
| Third-party dictation apps, which look for "the focused text field" | Only with accessibility | The focused element is a `textField` or `textArea` whose value or selection can be set | [zed#65111](https://github.com/zed-industries/zed/issues/65111), [zed#63874](https://github.com/zed-industries/zed/issues/63874), [flutter#191503](https://github.com/flutter/flutter/issues/191503) (issue) |
| Writing Tools, limited (results in a panel) | Yes | `validRequestorForSendType:returnType:` and `NSServicesMenuRequestor` | [WWDC24 session 10168](https://developer.apple.com/videos/play/wwdc2024/10168/) (Apple docs, session transcript) |
| Writing Tools, inline rewriting | Yes, with a lot of work | `NSWritingToolsCoordinator` and its delegate (macOS 15.2) | [NSWritingToolsCoordinator](https://developer.apple.com/documentation/appkit/nswritingtoolscoordinator) (Apple docs) |
| Siri or Apple Intelligence acting on text in a field | Unknown | — | Not verified: the macOS 27 notes cover App Intents only |
| Input methods (Chinese, Japanese, Korean) | Yes | Marked text and `validAttributesForMarkedText`. A real `firstRectForCharacterRange:` places the candidate window; `characterIndexForPoint:` handles clicks in the composition | [NSTextInputClient](https://developer.apple.com/documentation/appkit/nstextinputclient) (Apple docs) |
| Press-and-hold accents | Yes | Marked text and `insertText:replacementRange:`. The popup is placed with `firstRectForCharacterRange:` | Flutter source comment (section 2.10); [zed#30446](https://github.com/zed-industries/zed/issues/30446) (issue) |
| Emoji & Symbols viewer | Yes | It inserts through `insertText:` outside a key press. `orderFrontCharacterPalette:` opens it | [orderFrontCharacterPalette](https://developer.apple.com/documentation/appkit/nsapplication/orderfrontcharacterpalette(_:)) (Apple docs); [winit#3342](https://github.com/rust-windowing/winit/issues/3342) (issue) |
| Spelling, grammar, autocorrection, text replacement, smart quotes and dashes | Only if the framework does it | `NSTextCheckingClient` with `NSTextCheckingController`, or `NSSpellChecker` directly; the framework draws the marks | [NSSpellChecker](https://developer.apple.com/documentation/appkit/nsspellchecker), [NSTextCheckingController](https://developer.apple.com/documentation/appkit/nstextcheckingcontroller) (Apple docs); no Apple guide for custom views |
| Inline predictions (macOS 14+) | Probably, through marked text | `inlinePredictionType`; how custom views receive predictions is not documented | [inlinePredictionType](https://developer.apple.com/documentation/appkit/nstextinputtraits/inlinepredictiontype) (Apple docs); [WebKit bug 258228](https://bugs.webkit.org/show_bug.cgi?id=258228) (issue, single source) |
| One-time-code AutoFill | Probably (macOS 26+) | Offered when a text input is active. `contentType = .oneTimeCode` is required only when the app sets an opt-out key | [NSAutoFillRequiresTextContentTypeForOneTimeCodeOnMac](https://developer.apple.com/documentation/bundleresources/information-property-list/nsautofillrequirestextcontenttypeforonetimecodeonmac) (Apple docs); custom views inferred |
| Password AutoFill | **No documented path** | `NSTextContent.contentType`, on one of the AppKit classes Apple lists | [NSTextContent](https://developer.apple.com/documentation/appkit/nstextcontent) (Apple docs). Firefox has not solved it on its custom view: [Mozilla 1794105](https://bugzilla.mozilla.org/show_bug.cgi?id=1794105) (issue) |
| Look Up (force click, Control-Command-D) | Yes, by hand | Override `quickLookWithEvent:` and call `showDefinitionForAttributedString:atPoint:` | [quickLook(with:)](https://developer.apple.com/documentation/appkit/nsresponder/quicklook(with:)), [showDefinition](https://developer.apple.com/documentation/appkit/nsview/showdefinition(for:at:)) (Apple docs) |
| Services menu | Yes | `NSServicesMenuRequestor` | [validRequestor](https://developer.apple.com/documentation/appkit/nsresponder/validrequestor(forsendtype:returntype:)) (Apple docs) |
| Data detectors, link detection | By hand | The traits exist; the framework detects and draws | SDK headers; inferred |
| Live Text | Not a text-field feature | Images only (VisionKit `ImageAnalysisOverlayView`) | [ImageAnalysisOverlayView](https://developer.apple.com/documentation/visionkit/imageanalysisoverlayview) (Apple docs) |
| Translate | Through the Translation API | Whether the Translate menu item appears for custom views is not verified | [Translation](https://developer.apple.com/documentation/translation) (Apple docs) |
| VoiceOver and other accessibility clients | Yes, with every attribute in 1.1 | Section 1.1, accessibility | Apple docs as above |
| Standard key bindings, `DefaultKeyBinding.dict`, Emacs keys | Yes | Keys go through `interpretKeyEvents:`; the view implements `doCommandBySelector:` and the `NSStandardKeyBindingResponding` selectors | [interpretKeyEvents](https://developer.apple.com/documentation/appkit/nsresponder/interpretkeyevents(_:)), [NSStandardKeyBindingResponding](https://developer.apple.com/documentation/appkit/nsstandardkeybindingresponding), [Text System Defaults and Key Bindings](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/EventOverview/TextDefaultsBindings/TextDefaultsBindings.html) (Apple docs) |

**What the owner's concern rests on.** Two separate mechanisms find text fields (inferred from the documents and issues cited):

1. **The system's own input** (keyboard, input methods, the emoji viewer, macOS dictation) talks to the first responder through `NSTextInputClient`. Level (b) can satisfy this.
2. **Assistive and third-party tools** (VoiceOver, Voice Control's editing commands, third-party dictation apps) look for the focused accessibility element. They need it to be a text field whose text they can read and set.

Every public report we found of an app where "the OS can't find the text field" is of the second kind (inferred from the issues cited). A real AppKit field satisfies both mechanisms for free. A custom view must implement both.

### 1.3 Well-known toolkits at level (b)

| Toolkit | What it implements | Known gaps | Source |
|---|---|---|---|
| Chromium and Electron | `RenderWidgetHostViewCocoa`: `NSTextInputClient`, NSAccessibility, `NSServicesMenuRequestor`; Look Up | Writing Tools only in the limited form, through Services; the code works around a Writing Tools focus bug; no AutoFill or inline-prediction code found | [render_widget_host_view_cocoa.mm](https://chromium.googlesource.com/chromium/src/+/main/content/app_shim_remote_cocoa/render_widget_host_view_cocoa.mm) (source); [electron#44445](https://github.com/electron/electron/issues/44445) (issue) |
| Qt | `QNSView`: `NSTextInputClient`, `NSServicesMenuRequestor`, the Writing Tools anchor rectangle; accessibility text attributes | The selection rectangle comes from "crude heuristics" (Qt's own comment) | [qtbase cocoa plugin](https://github.com/qt/qtbase/tree/dev/src/plugins/platforms/cocoa) (source) |
| Flutter | A hidden `NSTextView` subclass as the input client (section 2.10) | No Writing Tools; rectangles for the caret only; accessibility tree built late | Section 2.10 |
| GPUI (Zed) | The required `NSTextInputClient` methods only | No Services, Writing Tools, spell checking, AutoFill or accessible text | Section 2.5 |
| Firefox | Custom view with `NSTextInputClient` | Password AutoFill unsolved | [Mozilla 1794105](https://bugzilla.mozilla.org/show_bug.cgi?id=1794105) (issue) |

### 1.4 Windows, briefly

- **Level (a).** Edit, RichEdit and the WinUI `TextBox` get input methods, the touch keyboard, voice typing and Narrator support from the system (inferred from the documents below).
- **Level (b), input.** Two routes (Microsoft docs):
  - Text Services Framework, where the app implements a text store ([ITextStoreACP2](https://learn.microsoft.com/en-us/windows/win32/api/textstor/nn-textstor-itextstoreacp2)).
  - The newer `CoreTextEditContext`, which receives text "from any text service": keyboard, speech, pen and handwriting ([Custom text input](https://learn.microsoft.com/en-us/windows/apps/develop/input/custom-text-input)).

  IMM32 alone covers only classic input methods (inferred).
- **Level (b), accessibility.** Edit and document controls should support the UI Automation Text pattern (`ITextProvider`, `ITextProvider2`, `ITextRangeProvider`) and the Value pattern, raise the text events, and keep the system caret at the insertion point ([Text and TextRange control patterns](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-implementingtextandtextrange)) (Microsoft docs). The touch keyboard appears only for a control that has a UI Automation peer and implements the right control patterns ([touch keyboard](https://learn.microsoft.com/en-us/windows/apps/develop/input/respond-to-the-presence-of-the-touch-keyboard)) (Microsoft docs).
- **A shortcut two candidates take: a windowless RichEdit** (`ITextServices2`) drawn into the framework's own surface (Native Shell and Exact, sections 2.2 and 2.3) (source). It is Windows' own editor, so it brings TSF and the system's text features while the framework keeps the drawing. Whether its UI Automation text support carries through a windowless host is not verified.
- Not verified: what voice typing (Win+H) and the emoji panel (Win+.) need from a custom control.

## 2. Each candidate on macOS, read from its source

Commits read on 2026-12-14 (shallow clones under the gitignored `build/research/src/`): Native Shell `7216449`, Rune `2276b3d`, Exact `5b829f7`, Blitz `9a1a31f`, Xilem `1b91b69`, GPUI (zed-industries/gpui) `bcf01c8`, FerroUI `a436ca9`, Day `8f33ebd`. winit was read at the tags the candidates pin (`v0.30.13`, `v0.31.0-beta.5`). Flutter and React Native macOS were read from their main branches through the GitHub API on the same day.

### 2.1 Summary table

"Works" here means: the code a feature depends on is present. Nothing was run. Features are those of section 1; "AX text" means VoiceOver can read and move by character, word and line inside the field.

| Candidate | macOS text field | Level | NSTextInputClient | AX text | AutoFill hints | Can host a native view |
|---|---|---|---|---|---|---|
| **Native Shell** | `NSTextField` / `NSSecureTextField`, `NSTextView` in `NSScrollView` | **(a)** | AppKit's own | AppKit's own | Not set (no `contentType` found) | Whole UI is AppKit views; also `WKWebView` etc. |
| **Exact** | `NSTextField`, `NSSecureTextField`, `NSSearchField`, `NSTextView` | **(a)** | AppKit's own | AppKit's own | Yes, from `autocomplete` | Yes (native views module) |
| **Day** | `NSTextField`, `NSSecureTextField`, `NSSearchField`, `NSTextView` | **(a)** | AppKit's own | AppKit's own | Yes, all types incl. password and one-time code | Whole UI is AppKit |
| React Native macOS (reference) | `NSTextField`, `NSTextView` | **(a)** | AppKit's own | AppKit's own | Not checked | Yes (it is AppKit) |
| Flutter macOS (reference) | Hidden `NSTextView` subclass as input client; `NSTextField` per field only when accessibility is on | **(b)**, with real AppKit objects behind it | Real substring; caret rect only; point lookup is a stub | Only when an assistive app is detected | Yes: username, password, one-time code | Yes (platform views) |
| **GPUI** | Own view | **(b)** | **Most complete of the self-drawn**: every range method answered from the editor | **No**: a field exposes only a whole-string value, no text ranges | No | Yes, macOS only, composited beneath GPUI content |
| **Rune** | Own view (forked winit) | **(b)** | Real selection and substring for the focused paragraph; caret rect only; point lookup is a stub | Yes (text runs through its AccessKit fork) | No | Yes, `El::native_view`, above the Metal layer, clipped in the same transaction |
| **FerroUI** | Own view (Avalonia's macOS backend, ported) | **(b)** | Real selection and substring; caret rect only; point lookup returns "not found" | Yes, full set of NSAccessibility text methods | Partly: URL, email, name, phone; **not** password or one-time code | Yes, `NativeControlHost`, with a sample that hosts a native text box |
| **Xilem on Masonry** | Own view (upstream winit 0.30.13) | **(b), minimal** | Stubs: no selection, no substring, caret rect only; text without composition is dropped | Yes (Masonry builds text runs) | No | No API found |
| **Dioxus Native on Blitz** | Own view (upstream winit 0.31.0-beta.5) | **(b), minimal** | Stubs: no selection, no substring, caret rect only | **No**: inputs carry a role but no text | No | No API found |

No candidate is at level (c): every self-drawing candidate gets at least winit's minimal `NSTextInputClient`.

### 2.2 Native Shell (github.com/longbridge/nsh)

**Level (a).** The macOS backend renders the whole app with AppKit views, Core Animation layers and CoreText, not with a GPU canvas (`docs/dev/macos.md`, line 3) (source). A text input is "an `NSTextField` (single line; `NSSecureTextField` for `secureTextEntry`) or an `NSTextView` in an `NSScrollView` (`multiline`)" (`crates/nsh-platform-macos/src/text_input.rs`, lines 1 to 3) (source). Native Shell draws the box (background, border, corners) itself and makes the AppKit editor borderless and transparent, with the app's font, colours, letter spacing and alignment (lines 7 to 10) (source). So text is AppKit's and the look is Native Shell's.

- Single-line fields are subclassed only to watch what the shared field editor reports (lines 24 to 32); multi-line inputs are `NSTextView` subclasses (lines 1892 to 1996) (source).
- Spelling, autocorrection, smart quotes, smart dashes and text replacement are switched on through AppKit's own `NSTextView` settings, following the user's system settings, and off for passwords (lines 4215 to 4230) (source).
- Composition (marked text) is AppKit's, followed and reported to app code (lines 40 to 49) (source).
- Placement follows scrolling, zoom and transformed ancestors; rounded clips of ancestors are copied onto the hosted field (lines 18 to 22) (source).
- **Gap:** we found no `contentType` setting, so AutoFill gets no hint of a username, password or one-time code field (source: no match for `contentType` or `NSTextContentType` in `crates/nsh-platform-macos/src`). `NSSecureTextField` is still used for passwords.
- **Exception: the code editor and rich-text editor are not level (a).** They draw their own text and keep "a native `Input` (the sink), invisible, 1 point wide and a row tall … at the primary caret" (`docs/dev/editor.md`, line 151; `docs/dev/rich-editor.md`, lines 195 to 217) (source). The sink holds at most 256 bytes and is emptied when the caret moves (`editor.md`, line 168), so system features that read the field's text see only that fragment (inferred).
- **Windows:** "Windows' own text box, a windowless RichEdit control … drawn with Direct2D into the window's target", which brings TSF input, dictation, the emoji panel, the touch keyboard and spell checking (`crates/nsh-platform-windows/src/text_input.rs`, lines 1 to 13; `richedit.rs`, lines 1 to 12) (source).

### 2.3 Exact (github.com/expo/exact)

**Level (a)** on macOS. `TextArea` is an `NSTextView` subclass, `Field` an `NSTextField` subclass, `FieldEditor` an `NSTextView`, `SecureField` an `NSSecureTextField` (`host/apple/Sources/ExactKit/Mac/TextAreaMac.swift`, lines 5, 1236, 1281, 1408) (source). `makeField` chooses `NSSecureTextField` for `type="password"`, `NSSearchField` for `type="search"`, and makes the field borderless and transparent, "the node paints its own box" (`ExactKit/Mac/NativeFieldsMac.swift`, lines 525 to 548) (source). AutoFill hints come from the `autocomplete` prop: `f.contentType = Autofill.contentType(props["autocomplete"], …)` (line 151) (source). The iOS fields also set inline prediction and Writing Tools behaviour (`ExactKit/IOS/NativeFieldsIOS.swift`, lines 143 to 154) (source); we found no Writing Tools setting on the Mac fields, so they keep AppKit's default (inferred).

On Windows and Linux the host is painted. Its Windows text field is a windowless RichEdit drawn through Direct2D (`host/ink/src/device/d3d11/rich_edit.rs`, lines 1 to 2) (source). Exact remains marked down for its separate UI language (D52).

### 2.4 Day (github.com/daybrite/day)

**Level (a).** The AppKit toolkit uses `NSTextField`, `NSSecureTextField` (`crates/day-toolkit-appkit/src/lib.rs`, line 2063), `NSSearchField` (`src/controls/searchfield.rs`, line 70) and, for multi-line text, "an editable NSTextView inside an NSScrollView" (`src/textarea.rs`, line 5) (source). It maps an input's purpose to `NSTextContentType`, including username, password, new password and one-time code (`lib.rs`, lines 13413 to 13424), and enables system word completion only for free text (line 13427) (source). On Windows it uses WinUI controls (`crates/day-toolkit-winui`) (source). Day was found not to fit for other reasons (spec 02, section 10.14).

### 2.5 GPUI (github.com/zed-industries/gpui)

**Level (b), the most complete `NSTextInputClient` among the self-drawing candidates.** The window's view adopts `NSTextInputClient` (`crates/gpui_platform_macos/src/window.rs`, lines 214 to 274) and forwards every method to the focused element's input handler (lines 3836 to 4058) (source):

- `selectedRange` and `markedRange` return the editor's real ranges (lines 3847 to 3861).
- `firstRectForCharacterRange:actualRange:` asks the editor for the bounds of the requested range (`bounds_for_range`), not only the caret (lines 3863 to 3891).
- `attributedSubstringForProposedRange:actualRange:` returns the editor's real text and adjusted range (lines 3955 to 3983).
- `characterIndexForPoint:` converts the screen point and asks the editor (lines 4051 to 4058).
- `insertText:replacementRange:` and `setMarkedText:…` pass the replacement range on (lines 3907 to 3953).
- `validAttributesForMarkedText` returns an empty array (lines 3836 to 3838), so an input method cannot pass clause underlines (inferred from the protocol).
- `doCommandBySelector:` ignores the selector and replays the keystroke through GPUI's own key bindings (lines 3985 to 4003), so macOS's standard key bindings and a user's `DefaultKeyBinding.dict` do not apply; GPUI's own keymap does (inferred).

It also has a Quick Look / Look Up module (`src/quick_look.rs`) (source). We found no spell checker, Services, Writing Tools or AutoFill code in the macOS platform crate (source: no match for `NSSpellChecker`, `validRequestor`, `writingTools`, `contentType`).

**Accessibility of text: missing.** Elements can set `aria_value` (a whole string) and a placeholder (`crates/gpui/src/elements/div.rs`, lines 1485 to 1496), but nothing in `crates/gpui/src` sets AccessKit text runs or a text selection (source: no match for `Role::TextRun`, `set_character_lengths` or `set_text_selection`). AccessKit's macOS adapter supports text ranges only for nodes that have text runs (section 2.11), so VoiceOver and Voice Control cannot move or select by character in a GPUI field (inferred). Zed's own tracker has reports that third-party dictation apps say "No text field focused" in Zed's agent input ([zed#65111](https://github.com/zed-industries/zed/issues/65111), open, 2026-10) and that Voice Control typing does not reach Zed's terminal ([zed#48285](https://github.com/zed-industries/zed/issues/48285), open) (issue).

**Native views.** `NativeView` places an `NSView` in a GPUI window, macOS only. It "is composited beneath the window's GPUI content and shows through wherever this handle is used as an element"; it is "treated as opaque, and is not affected by element opacity or transformations"; it takes keyboard input while its focus handle is focused, and unused keys come back to GPUI's bindings (`crates/gpui/src/window/native_view.rs`, lines 30 to 75) (source). An example puts an `NSTextView` beside a `WKWebView` (`crates/gpui/examples/native_view_appkit_field.rs`) (source). This is enough to host a real text field. The costs: no opacity or transforms on it, and anything GPUI draws over it must be painted later in the same frame (source, as quoted).

### 2.6 Rune (github.com/anomalyco/rune)

**Level (b), partial, with more system services than the others.** Rune forks winit and fills in parts of its `NSTextInputClient` (`vendor/winit/src/platform_impl/macos/view.rs`, lines 278 to 509) (source):

- `selectedRange` returns the app's selection in "the focused field's paragraph" that Rune publishes to the view (lines 298 to 312; `ime_text.rs`, line 9).
- `attributedSubstringForProposedRange:` returns text from that paragraph only, "for reconversion and Look Up" (lines 406 to 426).
- `setMarkedText:` and `insertText:` honour the replacement range (lines 315 to 330, 450 to 495), and `insertText:` outside a key press is committed, which Rune's comment names for "Emoji & Symbols picker, dictation" (lines 469 to 474).
- `validAttributesForMarkedText` returns underline and clause segment, so input-method clauses arrive (lines 399 to 404).
- **Stubs:** `characterIndexForPoint:` returns 0 (lines 428 to 432), and `firstRectForCharacterRange:` returns one stored caret rectangle whatever range is asked (lines 434 to 448).

Beyond the protocol: spell checking through `NSSpellChecker` (`crates/rune-spell/Cargo.toml`, line 6); smart quotes, dashes and text replacement reimplemented in Rust from the user's settings (`crates/rune-edit/src/substitutions.rs`, lines 1 to 3; `rune-spell/src/substitutions.rs`, line 3); Look Up through `showDefinitionForAttributedString:atPoint:` (`crates/rune/src/platform/macos/lookup.rs`) (source). We found no Writing Tools, Services or AutoFill code (source: no match).

**Accessibility of text: present.** Rune's text selection publishes AccessKit text runs (`crates/rune/src/el/text/selection/a11y.rs`), and its AccessKit macOS fork serves the range attributes (`vendor/accesskit_macos/src/node.rs`, lines 1385 to 1695) (source).

**Native views: the most complete embedding API we read.** `El::native_view` hosts an app's `NSView`, "such as a `WKWebView`, `MKMapView`, `NSTextField`". Frame, rectangular scroll and ancestor clip, corner radius, opacity, hit testing, paint order and hide transitions commit in the same `CATransaction` as the Metal frame; overlays painted above a hosted view (popovers, menus, tooltips, toasts) are punched out of it with a mask and a hit-test cut-out (`crates/rune/src/native_view/mod.rs`, lines 1 to 33) (source). Rune also takes no pull requests (spec 11), so any change we needed would go through issues.

**Windows:** IMM32 composition and reconversion (`crates/rune/README.md`, line 226); we found no TSF text store (source: no match for `ITextStoreACP`).

### 2.7 FerroUI (github.com/wieslawsoltes/FerroUI)

**Level (b).** `FrnView` is a port of Avalonia's macOS view and adopts `NSTextInputClient` and `NSTextContent` (`native/FerroUI.Native/src/OSX/FrnView.h`, line 12) (source). In `FrnView.mm`:

- `selectedRange` and `markedRange` are real, clamped to the surrounding text the app supplies (lines 991 to 1011).
- `attributedSubstringForProposedRange:` returns real text, intersected with the document as Apple's documentation asks (lines 1081 to 1104).
- `insertText:replacementRange:` distinguishes input-method commits from direct text and uses the replacement range (lines 1106 to 1165).
- **Stubs:** `characterIndexForPoint:` returns `NSNotFound` (lines 1171 to 1174); `firstRectForCharacterRange:` returns the caret rectangle only (lines 1176 to 1191); `validAttributesForMarkedText` is empty (lines 1076 to 1079).
- AutoFill hints are set for URL, email, name and phone only, and a secure field limits input sources to Roman ones, "as `NSSecureTextField` does" (lines 1370 to 1394). There is no password or one-time-code type, so password AutoFill gets no hint (inferred).

**Accessibility of text: present and complete.** `automation.mm` maps editable text to `NSAccessibilityTextFieldRole` or `TextAreaRole` (lines 195 to 197) and implements value, settable value, selected range and text, visible range, string, attributed string, frame for range, range for position, line for index and range for line (lines 347 to 527) (source).

**Native views:** `NativeControlHost` (`native/FerroUI.Native/src/OSX/controlhost.mm`), with a sample that hosts a real macOS text box (`samples/IntegrationTestApp/Embedding/mac_os_text_box_factory.rs`) (source). In Avalonia, from which this comes, native controls sit above the drawn surface and cannot be overdrawn (inferred from the design; not verified in FerroUI).

### 2.8 Xilem on Masonry (github.com/linebender/xilem)

**Level (b), minimal.** Masonry pins winit 0.30.13 (`Cargo.toml`, line 66) (source), whose view (`src/platform_impl/macos/view.rs` at `v0.30.13`) (source):

- returns `{NSNotFound, 0}` from `selectedRange` (lines 263 to 267) and `nil` from `attributedSubstringForProposedRange:` (lines 361 to 368);
- returns 0 from `characterIndexForPoint:` and a single stored rectangle from `firstRectForCharacterRange:` (lines 371 to 390);
- ignores the replacement range ("TODO", line 394) and **commits text from `insertText:` only when there is marked text** (lines 410 to 415).

Text that arrives without composition and outside a key press, which is how the Character Viewer delivers it, is therefore dropped ([winit#3342](https://github.com/rust-windowing/winit/issues/3342), open; fix proposed for 0.30 in [winit#4878](https://github.com/rust-windowing/winit/pull/4878)) (source, issue). A winit issue reports that macOS dictation also drops text because `selectedRange` returns "not found" ([winit#4666](https://github.com/rust-windowing/winit/issues/4666), open, 2026-08) (issue; the stated cause is the reporter's analysis, not verified). Voice Control is an open request ([winit#4218](https://github.com/rust-windowing/winit/issues/4218)) (issue).

**Accessibility of text: present.** Masonry maps Parley layouts onto AccessKit text runs with character lengths (`masonry_core/src/core/text_accessibility.rs`, lines 21 to 27, 490) (source). No native-view embedding API was found (source: no match for `NSView` or `HasWindowHandle` use in the Masonry and Xilem crates).

### 2.9 Dioxus Native on Blitz (github.com/DioxusLabs/blitz)

**Level (b), minimal.** Blitz pins winit `=0.31.0-beta.5` (`Cargo.toml`, line 142) (source). At that tag (`winit-appkit/src/view.rs`) `selectedRange` still returns "not found", `attributedSubstringForProposedRange:` returns `nil`, `characterIndexForPoint:` returns 0, `firstRectForCharacterRange:` returns one stored rectangle and the replacement range is ignored (lines 261 to 390); unlike 0.30, text from the Character Viewer outside a key press is committed (lines 414 to 426) (source). Blitz enables input with no capabilities beyond a cursor area (`packages/blitz-shell/src/lib.rs`, lines 150 to 165) (source). Dictation is likely affected as in 2.8 (inferred from winit#4666).

**Accessibility of text: missing for inputs.** Inputs get `TextInput`, `MultilineTextInput` or `PasswordInput` roles (`packages/blitz-dom/src/accessibility.rs`, lines 277, 395, 425 to 431), but no value, selection or character lengths; only plain text nodes become `TextRun` nodes with a value (lines 172 to 175) (source). This matches what the Dioxus proof found (spec 02, section 10.6). No native-view embedding API was found (source).

### 2.10 Flutter and React Native macOS (reference)

**Flutter.** `FlutterTextInputPlugin` "is" an `NSTextView` subclass that is never shown: it receives input for the focused Flutter field and overrides the `NSTextInputClient` methods to talk to Dart (`engine/src/flutter/shell/platform/darwin/macos/framework/Source/FlutterTextInputPlugin.h`, line 41) (source). "When accessibility is on, accessibility bridge creates a NSTextField, i.e. FlutterTextField, for every text field", and the plugin is its field editor (lines 29 to 40) (source). In `FlutterTextInputPlugin.mm`: the substring is real (lines 990 to 1004); `firstRectForCharacterRange:` "only determines position of caret instead of any arbitrary range, but it's enough to properly position accent selection popup" (lines 1056 to 1062); `characterIndexForPoint:` is a "TODO" returning 0 (lines 1064 to 1068); AutoFill types are set from Dart's hints, username, password and one-time code (lines 122 to 145, 449) (source). Known gaps: Writing Tools on macOS is an open request ([flutter#150453](https://github.com/flutter/flutter/issues/150453)) (issue), and third-party dictation tools "cannot detect Flutter TextFields" because the accessibility tree is not built until an assistive app is detected ([flutter#191503](https://github.com/flutter/flutter/issues/191503), open, 2026-08) (issue).

**React Native macOS.** Single-line input is `RCTUITextField : NSTextField` (`packages/react-native/Libraries/Text/TextInput/Singleline/RCTUITextField.h`, line 23), and multi-line is `RCTUITextView : UITextView` with `#define UITextView NSTextView` on macOS (`Multiline/RCTUITextView.h`, line 20; `Libraries/Text/RCTTextUIKit.h`, line 47) (source). Level (a).

### 2.11 AccessKit's macOS adapter

Upstream AccessKit (`adapters/macos/src/node.rs`, main branch) maps text inputs to `NSAccessibilityTextFieldRole` and `TextAreaRole` (lines 64, 84) and implements the number of characters, selected text and range, insertion line, range for line, range for position, string and attributed string for range, frame for range, line for index and range for index (lines 760 to 1003) (source). Setting the value or the selected range is allowed only on nodes that "support text ranges" (lines 1239 to 1271) (source), which means the framework must publish text runs. We found no `setAccessibilitySelectedText:` (source: no match), which some tools use to insert at the caret (inferred; not verified). So a framework on AccessKit gets the accessibility half of level (b) if, and only if, it publishes text runs: Masonry and Rune do, Blitz and GPUI do not.

## 3. What this means

### 3.1 Which candidates meet D53 as written

D53 asks that text handling on macOS "at least use the platform's native underlying controls". Read literally, that means level (a).

- **Meet it:** Native Shell, Exact and Day. Each uses `NSTextField`, `NSSecureTextField` and `NSTextView` for every ordinary text input. Native Shell's code editor and rich-text editor are the exception, because they type through a small hidden field (section 2.2). React Native macOS also meets it, as a reference.
- **Do not meet it:** GPUI, Rune, FerroUI, Xilem on Masonry and Dioxus Native on Blitz. Each draws its own field on a view of its own. Flutter does not meet it either: its input client happens to be an `NSTextView` subclass, but one that is hidden and has its methods overridden (inferred).

### 3.2 Which could meet its intent at level (b), and what a user would miss

D53's stated intent is that "the OS will be able to find text fields" for dictation, Siri and the like. Section 1.2 shows that level (b) can meet most of that, but only with a complete implementation. No self-drawing candidate has one today.

| Candidate | Closest to the intent? | What a user would miss today (from sections 1 and 2) |
|---|---|---|
| **FerroUI** | Close on accessibility, middling on input | Password AutoFill (no hint); spelling marks unless done in the app (not verified); Writing Tools; the dictation cursor; clicks in a composition; any range rectangle except the caret's |
| **Rune** | Close on input services, good on accessibility | Writing Tools; Services; AutoFill; the dictation cursor; rectangles for ranges other than the caret's, so input-method and dictation popups sit at the caret; text outside the focused paragraph is invisible to reconversion and Look Up |
| **GPUI** | Best input protocol, weakest accessibility | VoiceOver and Voice Control cannot read or select inside fields; third-party dictation apps report no text field (Zed issues); no spelling, Services, Writing Tools or AutoFill; macOS key bindings replaced by GPUI's own |
| **Xilem on Masonry** | Far | Accessibility text works, but the input client is a stub: no reconversion, the Character Viewer drops text, dictation reportedly drops text; none of the system services |
| **Dioxus Native on Blitz** | Farthest | Stub input client and no readable text in fields |

All five would need work in the framework, and for Xilem and Blitz the work is in winit, where pull requests to fix the Character Viewer and dictation have been open since October 2026 ([winit#4784](https://github.com/rust-windowing/winit/pull/4784), [winit#4748](https://github.com/rust-windowing/winit/pull/4748), [winit#4878](https://github.com/rust-windowing/winit/pull/4878)) (issue).

### 3.3 Design options for a self-drawing framework that must meet D53

**Option 1: a native field embedded in the drawn surface, always.** Every text input is a real `NSTextField` or `NSTextView` placed over the drawn UI. The framework draws the box around it, and the native editor draws only the text, transparent and borderless. This is what Native Shell and Exact do on macOS, inside UIs that are otherwise their own.

- **Gains:** level (a) for every feature in section 1, with no protocol work. The editors' behaviour matches the platform exactly.
- **Pitfalls, from the code we read:**
  - **Compositing order.** Native views sit above a Metal layer (Rune) or beneath the whole frame (GPUI). Popovers, menus and tooltips drawn over a field must be cut out of it (Rune masks them) or drawn later in the frame (GPUI). A field is opaque to framework opacity and transforms in GPUI. Native Shell copies rounded ancestor clips onto the field and hosts it above transformed ancestors (section 2.2).
  - **Scrolling and animation.** The field's frame must move in the same transaction as the drawn frame, or it lags by a frame while scrolling. Rune commits both in one `CATransaction`; Native Shell updates bounds on every scroll step.
  - **Focus and keys.** Two focus systems must agree. GPUI documents which keys reach its bindings before or after the native view.
  - **Look.** The text is drawn by AppKit, so text rendering, caret, selection colour and focus ring are AppKit's unless overridden (Native Shell and Exact set font, colours and letter spacing, and turn off the focus ring). Text will not be pixel-identical to the framework's own text renderer, which matters where read-only text and editable text sit side by side (inferred).
  - **Cost.** One `NSView` per field. Native Shell's AppKit backend shows that this scales to whole UIs; for a GPU-drawn framework with many fields in a long list, fields that scroll out of view would need recycling (inferred).
- **Fits:** Rune (its `El::native_view` already does the hard parts) and GPUI (its `NativeView`, with the transform and opacity limits). FerroUI has `NativeControlHost`. Xilem and Blitz have no embedding API, so one would have to be added alongside a winit window, which winit does not help with (inferred).

**Option 2: a native field only while editing.** The framework draws every field itself, and puts a real field over it when it gains focus, removing it on blur. We did not read a candidate that does this; it is a common pattern elsewhere (not verified).

- **Gains:** most features work while the user is typing. There are fewer native views.
- **Pitfalls:**
  - Features that act on a field without focus see nothing: VoiceOver browsing a form, Voice Control's "show numbers" and "click", password AutoFill offering on the username field before it is focused, third-party tools enumerating fields (inferred from section 1.2).
  - The switch must be invisible. Font metrics, line breaking, the caret's position and scroll offset must match between the two renderers or the text jumps on focus (inferred).
  - Accessibility must still describe the unfocused fields, so level (b) accessibility is needed anyway.

**Option 3: a hidden native field as an input sink.** The framework draws the text and keeps an invisible `NSTextView` at the caret to receive input. Flutter does this with an `NSTextView` subclass, and Native Shell's code editor with a 1-point-wide input (sections 2.2 and 2.10).

- **Gains:** input methods, the emoji viewer, dictation and some corrections come from AppKit.
- **Pitfalls:** the system sees only what the sink holds (256 bytes in Native Shell's editor). Spelling, Look Up, Writing Tools and reconversion therefore see a fragment, and the sink's rectangles are not where the text is drawn. Flutter overrides the rectangle methods to fix the second problem, but returns the caret only. Accessibility still needs its own work (Flutter's hidden `NSTextField`s).

**Option 4: full level (b) in the framework.** One drawn view implements everything in section 1.2 itself:

- the complete `NSTextInputClient`, with real rectangles for any range;
- `NSTextInsertionIndicator` and the macOS 14 visible-rect methods;
- `NSTextCheckingClient` with `NSTextCheckingController`, or `NSSpellChecker` with drawn marks;
- `NSServicesMenuRequestor`, Look Up and `NSWritingToolsCoordinator`;
- the macOS key bindings through `interpretKeyEvents:`;
- the full NSAccessibility text set, which AccessKit provides if the framework publishes text runs.

- **Gains:** one look everywhere, and the same model on every platform. The text engine (Parley, in most candidates) stays ours.
- **Pitfalls:**
  - Password AutoFill has no documented path for a custom view; Firefox has not solved it (section 1.2).
  - Voice Control and Siri requirements are undocumented, so conformance can only be tested, not read.
  - Apple adds a feature most years (inline predictions in 14, Writing Tools in 15, one-time codes in 26, the selection manager in 27). Each needs work in the framework, where an AppKit field gets it for free.
  - Nobody we read is complete. Chromium and Qt, with large teams, still lack parts.

**Inferred summary.** Options 1 and 4 are the only ones that meet D53's intent for every feature the owner named, and only option 1 meets its letter. Option 1 is far less work wherever the framework already has a native-view mechanism that composes in the same transaction (Rune today, GPUI with limits). Option 4 keeps one look but leaves at least password AutoFill without a documented path. A mixed answer is possible: option 1 for ordinary fields, and option 4 for editors that must draw their own text (code, rich text), as Native Shell does.

## 4. What we could not find out

- How macOS dictation, Voice Control's "select" and "correct" commands, and Siri or Apple Intelligence decide what a text field is. Apple publishes no developer requirements for them. Section 1.2's split between input and accessibility comes from bug reports and is inferred.
- Whether password or contact AutoFill can work on a custom view at all.
- How inline predictions reach a custom view. One WebKit bug says they come as marked text.
- Whether the Translate menu item appears for custom views.
- Whether winit 0.31.0-beta.5 still drops dictation, as reported for winit 0.30 (winit#4666). Its `selectedRange` is unchanged, so we expect so.
- On Windows: what voice typing and the emoji panel need from a custom control, and whether a windowless RichEdit exposes UI Automation text through its host.
- Nothing here was run. Every "works" in section 2 means only that the code is present.

**Claims that rest on a single source:**

- The dictation failure in winit (winit#4666): one reporter's analysis.
- Inline predictions arriving as marked text: one WebKit bug.
- Third-party dictation apps needing an accessibility text field: a few issue reports, in Zed and Flutter, about two such apps.
- The current macOS version (27.2 released, 27.3 in beta): Apple's release-notes index only.
- The Chromium and Qt rows of section 1.3: one reading of each file, by a separate research pass. We did not read those files ourselves.
