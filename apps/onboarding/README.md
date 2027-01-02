# Onboarding

The computer entry in `src/main.tsx` runs only when the session sets
`ROUGE_SETUP=computer` ([startup contract](../../os/docs/setup.md)).
It asks the account service whether the computer is new and draws on the
main display. The image still uses its stand-in pending a first sign-in trial.

Welcome starts from two unanswered [computer settings](../../os/docs/computer-answers.md).
A saved language or keyboard wins over the installer's suggestions.
Setup keeps edits in memory and sends the language first. A missing
reply leaves the draft open. On Continue, setup checks both the saved and
active values again before it proceeds. A restart with just one saved
choice resumes on Language and keyboard. With both confirmed it resumes
on Wi-Fi. A confirmed time zone resumes on Privacy. A real confirmation
on a shell surface needs Kit T2956.

Wi-Fi can be skipped. The time zone picker searches the offline city list
and checks each result against the computer’s list of time zones. The
installer can suggest a zone. The computer’s initial UTC alone leaves the
choice empty. Explicit UTC saves as `Etc/UTC`. Continue checks that the
chosen zone is both saved and in force. A later change takes the person
back to the choice.

Choosing a language changes the running program immediately. A chosen
keyboard stays selected. Going back keeps both choices in the draft.
Only Continue saves them to the computer. A saved regional locale takes
precedence over the installer suggestion. The canvas shares its language
with other previews and never changes it from this selector.

The canvas examples use local drafts, generated networks and a small
list of sample cities. They do not create an account, save preferences,
join a network or send reports.

Only a new form starts with all three switches on
([D576](../../decisions/D576-first-setup-privacy.md)). When restoring
an account, pass its saved answers, or an empty object if none are present.
Each missing answer stays off. Text in the optional city field stays in
the draft until the person selects a place from the offline list. The
city used to choose a time zone never supplies a location for Privacy.

Each panel of computer setup takes the keyboard as it comes: its first
control, or its button where it has none. Personal setup starts with
nothing chosen. `test/focus/walk.py` walks the panels with real keys in a
headless session, under sway and under our compositor; it says at its top
how to build and run it.

After Privacy the person names the account and computer. Continue saves
the offered or edited computer name and checks the active and saved
settings again. Only then does it send the account service the confirmed
language, keyboard and Privacy answers with the first account request.

The [first-account operation](../../kit/docs/proposals/first-account.md)
owns the recovery key and the single sign-in attempt. Back asks before
discarding a key. Returning after a key becomes invalid keeps the names
but clears both secure fields. The program never writes either password
or the recovery key to its draft. Once the key is confirmed, the system
takes over even if sign-in fails.

The signed-in entry in `src/personal.tsx` takes the compositor’s
[Personal setup line](../../kit/docs/shell-surfaces.md#personal-setups-line)
for a new account. It covers each named display with the gold background
and fades into the selected wallpaper. Only the main display has the
panel, keyboard, pointer and level indicator. One account watch and one
set of choices stay active when the main display changes.

Its appearance controller reads the theme, wallpaper and accent together.
Opening the page leaves them alone. A selection saves immediately. A
refused selection needs a new choice before setup can finish. On first
use, **Go to Desktop** saves Sunset and Match Wallpaper if those choices
are still unanswered.
An explicit gradient or manual color survives a restart. The desktop
renames each picture it keeps, so setup compares its contents with the
shipped files to identify the selected tile.

After the appearance saves succeed, setup checks the signed-in account's
revision and permission before asking to end setup. Only a valid account reading can start the fade over
the real desktop. A missing reply never triggers a retry. If a preview
cannot load, the previous background stays visible. Selecting that picture
again retries the preview. Command-Escape lets the person use the desktop
until the next sign-in, with setup still due.

The five pictures in `wallpapers/` come from the
[approved gradients](../../kit/apps/prototypes/materials/wallpaper-tint.ts)
at `57992a692b`. Each lossless WebP samples the gradient at pixel centers
across 3888 × 2448 pixels. The adjacent `.webp.json` file gives the accent
for Match Wallpaper (T2949).

Run `tools/yarn workspace @rouge-apps/onboarding build` to build both
`dist/app.mjs` (computer setup) and `dist/personal.mjs` (signed in).
Keep `dist/app.locales/` and `dist/personal.locales/` with their respective
bundles, and `package.json` and `wallpapers/` beside `dist/`. The package
declares `drawsPersonalSetup`. Only the signed-in bundle is for the shell
piece. Installing that piece and changing the computer's startup program
are separate steps (T2944).

Run `node --test apps/onboarding/test/*.test.mjs` from the repository root
to check drafts, restored choices, confirmation, Wi-Fi and city search.
The signed-in checks use a socket with simulated display events, input,
image loads, settings and account services. They do not verify the installed
handoff, real display changes or the timing of the first and last frames.
