## 2026-12-31: a segmented control's labels can cross-fade (T372)

With `isCrossFading`, a `SegmentedControl` given other options (a window's tabs from one page to the
next) cross-fades its labels and pill in place, and the track takes their width. Off by default. It
does nothing with `hasEqualSegments`. What leaves, blurs or arrives is cut at the track and at its own
segment. With Reduce Motion, words and width change at once.
