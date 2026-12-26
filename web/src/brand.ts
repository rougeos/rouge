// Centralized brand configuration.
// Keep product name, copy, links, and domain references here so renaming under Q79 is a single-file change.
export const BRAND = {
  name: 'Rouge',
  tagline: 'An immutable Linux operating system built for speed, reliability, and agents.',
  description:
    'Immutable from-source base, reproducible cloud builds, a Rust desktop environment, containerized apps and dev environments, and first-class agent workspaces.',
  repoUrl: 'https://github.com/rougeos/rouge',
  domain: 'rouge.example',
  workerName: 'rouge-web',
} as const
