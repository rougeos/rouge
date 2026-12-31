# Onboarding

This workspace contains the setup panel and the Privacy page. The canvas
examples use local drafts. They do not create an account, save preferences
or send reports. There is no installed program in this workspace yet.

Only a new form starts with all three switches on
([D576](../../decisions/D576-first-setup-privacy.md)). When restoring
an account, pass its saved answers, or an empty object if none are present.
Each missing answer stays off. Text in the optional city field stays in
the draft until the person selects a place from the offline list. The
canvas has one example selection and no city lookup.

Run `node --test apps/onboarding/test/*.test.mjs` from the repository root
to check drafts, restored choices and confirmation.
