// The accent that a drawn icon takes its colors from (design/folder-icons.md): the theme's
// (`--color-accent`, design/theme.css), and its light value in dark too, since the dark one, darkened
// again for a side and a shade, makes a brown folder.
//
// An app cannot read the accent that a person chose yet: once it can, this is the one place that
// changes (T1530).

/** `#rrggbb`. */
export const useIconAccent = (): string => "#f0b100";
