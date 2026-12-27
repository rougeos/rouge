---
id: T1636
title: Compare default file formats for documents, spreadsheets and presentations
status: in-progress
owner: Apps document formats agent
area: apps
created: 2026-12-26
updated: 2026-12-27T15:35Z
blocked: No matching editor was available for the comparison. Test saving and reopening in the intended editors before recommending a default under Q536. Keep the original for comparison.
parent: T1635
---

## Goal

The owner suggested DOCX, XLSX and PPTX on 26 December 2026. Compare using them directly with offering import and export. The three formats can have different answers.

Before recommending a default, open, edit, save and reopen representative documents in both editors. Check a formatted page with a table, a workbook with formulas across sheets and a deck with a master layout and speaker notes.

## Done when

- [ ] Identify what changes after a small unrelated edit and what is preserved. Include unsupported content and a safe way to keep the original.
- [ ] Report the tradeoffs for each editor and put the choice in the owner’s inbox before adopting any default.

## Log

- 2026-12-26T18:51Z started: Prepare generated examples and a comparison for edits to a page, workbook and presentation. Keep format choices open. Distinguish what can be checked locally from a future round trip through each editor.
- 2026-12-26T18:52Z Neither local isolated Python has document editing libraries, and the project dependencies and command path have no suitable office editor. No application was opened.
  - I will use generated packages and one small edit per copy, including controls that lose unrelated content while leaving visible text or a cached number unchanged. This checks detection only. Editor round trips remain open.
- 2026-12-26T18:55Z Three generated packages reopened with only the intended label changed. All originals kept their hashes. A second run produced the same nine files.
  - Checks rejected a missing DOCX repeat-header setting, an XLSX formula replaced by its cached 42, and disconnected PPTX notes still present in the package.
  - These are ZIP and XML controls only. Both editors still need to save and reopen real examples, including pagination, recalculation and inherited slide layouts. Q536 remains open.
- 2026-12-26T19:02Z My replay reproduced the nine file hashes, including the three damaged copies. The checks caught a missing repeated row heading, a formula replaced by its last result and speaker notes that the slide could no longer reach.
  - This checks the examples. It cannot establish what either editor preserves.
- 2026-12-26T19:02Z blocked: No matching editor was available for the comparison. Test saving and reopening in the intended editors before recommending a default under Q536. Keep the original for comparison.
- 2026-12-27T09:01Z T2013 tried the existing Linux LibreOffice package with generated copies. The app printed its version but returned no document from the first conversion. Neither spreadsheets nor presentations reached the editor. Try the document again on the published image in T1138. Q536 remains open.
- 2026-12-27T14:29Z T1138 confirmed a real Word edit in LibreOffice on the test PC. It did not check the repeating table header. T2013 now covers the same one-word edit in all three formats. This extra editor is only a comparison.
- 2026-12-27T15:35Z T2013 reopened all three generated samples in LibreOffice 26.8.4.1. Calc recalculated 42 to 48 in a separate unsaved change. Writer reset an unused footer distance. Impress added title coordinates to the slide and changed the notes theme while keeping the notes.
  - In the intended editors, move the layout title after saving to check inheritance and try a multi-page table with a real footer. Check the notes view and theme as well as the text. The choice of defaults remains open for each format.
