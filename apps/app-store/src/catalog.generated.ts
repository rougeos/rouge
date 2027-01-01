// Package declarations frozen for the Software canvas. Used only for previews.
export const CATALOG = [
  {
    "source": "flatpak",
    "id": "com.rougeos.TestSample",
    "name": "Sample",
    "summary": "Keep a list of short notes",
    "description": "Add short notes to a list, and remove the ones you no longer need.",
    "license": "MIT",
    "requestGroups": "[Context]\nsockets=wayland;\ndevices=dri;"
  },
  {
    "source": "system",
    "id": "com.rougeos.Files",
    "name": "Files",
    "summary": "Browse your files",
    "description": "Shows the folders in your Files folder, and filters the one that is open by name.",
    "license": "GPL-3.0-only",
    "opens": [
      "inode/directory"
    ],
    "opensWithin": "home",
    "runsWithoutWindow": true
  },
  {
    "source": "flatpak",
    "id": "org.rouge.Test",
    "name": "Rouge test app",
    "requestGroups": "[Context]\nfilesystems=home;"
  }
] as const;
