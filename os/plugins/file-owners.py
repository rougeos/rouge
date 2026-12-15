"""file-owners: which element installed each file of an image.

Writes /owners.json: for every file, symlink and special file in the
artifacts of this element's build dependencies (recursively, in staging
order; when two elements install one path, the later one wins, as in a
compose), the element and what it installed:

    {"version": 1,
     "elements": ["freedesktop-sdk:components/bash.bst", ...],
     "files": [["usr/bin/bash", 0, "f:<sha256 of the content>"],
               ["usr/bin/sh", 0, "l:<link target>"], ...]}

A file whose content in the final image differs from its element's
(rewritten by an integration command) can be told apart by its digest;
layerkeep (os/layerkeep) uses this to cut the image into layers. The
digests are read from BuildStream's content store; nothing is hashed here.

The idea of reading ownership from BuildStream's artifacts is Dakota's
(github.com/projectbluefin/dakota, plugins/chunkah-ownership.py, MIT
License); this plugin is written anew and depends on no layering tool.
"""

import json

from buildstream import Element
from buildstream.storage.directory import FileType


class FileOwnersElement(Element):
    BST_MIN_VERSION = "2.0"
    BST_FORBID_SOURCES = True
    BST_FORBID_RDEPENDS = True
    BST_RUN_COMMANDS = False

    def configure(self, node):
        node.validate_keys([])

    def preflight(self):
        pass

    def get_unique_key(self):
        return {"format": 1}

    def configure_sandbox(self, sandbox):
        pass

    def stage(self, sandbox):
        self._deps = list(self.dependencies())
        with self.timed_activity("Staging {} artifacts".format(len(self._deps)), silent_nested=True):
            for i, dep in enumerate(self._deps):
                dep.stage_artifact(sandbox, path="owners/{:05d}".format(i))

    def assemble(self, sandbox):
        root = sandbox.get_virtual_directory()
        elements = []
        files = {}
        for i, dep in enumerate(self._deps):
            sub = "owners/{:05d}".format(i)
            if not root.exists(sub):
                continue
            d = root.open_directory(sub)
            idx = None
            for path in d.list_relative_paths():
                st = d.stat(path)
                if st.file_type == FileType.DIRECTORY:
                    continue
                if st.file_type == FileType.REGULAR_FILE:
                    sig = "f:" + d.file_digest(path)
                elif st.file_type == FileType.SYMLINK:
                    sig = "l:" + d.readlink(path)
                else:
                    sig = "o"
                if idx is None:
                    elements.append("{}:{}".format(dep.project_name, dep.name))
                    idx = len(elements) - 1
                files[path] = [path, idx, sig]
        out = root.open_directory("output", create=True)
        with out.open_file("owners.json", mode="w") as f:
            json.dump({"version": 1, "elements": elements, "files": [files[p] for p in sorted(files)]},
                      f, separators=(",", ":"))
            f.write("\n")
        self.info("{} files from {} elements".format(len(files), len(elements)))
        return "/output"


def setup():
    return FileOwnersElement
