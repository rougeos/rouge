export const EN_MESSAGES = {
  "meta.pageTitle": "{section} — {brand}",
  "brand.tagline":
    "An immutable Linux operating system built for speed, reliability, and agents.",
  "brand.description":
    "Immutable from-source base, reproducible cloud builds, a Rust desktop environment, containerized apps and dev environments, and first-class agent workspaces.",
  "brand.statusLabel": "Early development",

  "shell.skipToContent": "Skip to content",
  "shell.primaryNav": "Primary navigation",
  "shell.mobileNav": "Mobile navigation",
  "shell.openMenu": "Open navigation menu",
  "shell.closeMenu": "Close navigation menu",
  "shell.appearanceGroup": "Appearance",
  "shell.appearance.system": "System",
  "shell.appearance.light": "Light",
  "shell.appearance.dark": "Dark",

  "nav.overview": "Overview",
  "nav.guide": "User Guide",
  "nav.help": "Start-up help",
  "nav.rfds": "RFDs",
  "nav.github": "GitHub",

  "footer.heading.product": "Product",
  "footer.heading.architecture": "Architecture",
  "footer.heading.project": "Project",
  "footer.link.vision": "Vision",
  "footer.link.health": "Service health",
  "footer.defaultLicense": "{license} by default",
  "footer.kitLicense": "Kit app framework ({license})",
  "footer.statusNote": "Open-source operating system in active development.",

  "rfds.description":
    "Every core architectural decision in {brand} is recorded in git with its context, options considered, and accepted trade-offs.",
  "rfds.notFound.title": "Decision record not found",
  "help.meta.description":
    "Recovery steps for a {brand} computer that could not start or whose installation did not finish.",

  "notFound.eyebrow": "404",
  "notFound.title": "Page not found",
  "notFound.description": "The page you requested does not exist on {brand}.",
  "notFound.backHome": "Back to Overview",
} as const;

export type MessageKey = keyof typeof EN_MESSAGES;
export type Messages = Record<MessageKey, string>;
