# Onboarding

The computer entry in `src/main.tsx` runs only when the session sets
`ROUGE_SETUP=computer` ([startup contract](../../os/docs/setup.md)).
It asks the account service whether the computer is new and draws on the
main display. The image still uses its stand-in. The program currently
stops on Wi-Fi, before time zone, Privacy, account creation or sign-in.

Welcome starts from two unanswered [computer settings](../../os/docs/computer-answers.md).
A saved language or keyboard wins over the installer's suggestions.
Setup keeps edits in memory and sends the language first. A missing
reply leaves the draft open. On Continue, setup checks both the saved and
active values again before it proceeds. A restart with just one saved
choice resumes on Language and keyboard. With both confirmed it resumes
on Wi-Fi. A real confirmation on a shell surface needs Kit T2956.

Choosing a language changes the running program immediately. A chosen
keyboard stays selected. Going back keeps both choices in the draft.
Only Continue saves them to the computer. A saved regional locale takes
precedence over the installer suggestion. The canvas shares its language
with other previews and never changes it from this selector.

The canvas examples use local drafts and generated networks. They do
not create an account, save preferences, join a network or send reports.
The Privacy example is separate from the computer entry.

Only a new form starts with all three switches on
([D576](../../decisions/D576-first-setup-privacy.md)). When restoring
an account, pass its saved answers, or an empty object if none are present.
Each missing answer stays off. Text in the optional city field stays in
the draft until the person selects a place from the offline list. The
canvas has one example selection and no city lookup.

The signed-in program still needs its own entry and display surfaces.
Its completion controller watches the signed-in account and accepts Finish
only after the appearance choices have been saved. It checks the current
revision and permission before requesting completion. Only a valid
account reading can end setup. A missing reply never triggers a retry.

The five pictures in `wallpapers/` come from the
[approved gradients](../../kit/apps/prototypes/materials/wallpaper-tint.ts)
at `57992a692b`. Each lossless WebP samples the gradient at pixel centers
across 3888 × 2448 pixels. The adjacent `.webp.json` file gives the accent
for Match Wallpaper (T2949). These files still need the signed-in setup
program and an installation location.

Run `node --test apps/onboarding/test/*.test.mjs` from the repository root
to check drafts, restored choices, confirmation and Wi-Fi. Build the bundle
with `tools/yarn workspace @rouge-apps/onboarding build`.
