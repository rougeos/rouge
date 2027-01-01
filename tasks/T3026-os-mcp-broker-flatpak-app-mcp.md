---
id: T3026
title: OS MCP broker: Flatpak app MCP declarations, unified code-mode gateway, and third-party AI client access
status: queued
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T10:19Z
parent: T1613
---

## Goal

Design a standard way for Flatpak apps to declare native MCP servers so Rouge discovers them automatically and exposes them through a central OS MCP broker (extending spec 38 / D437 / T1928) — both to built-in agents and, behind a dedicated permission, to third-party AI apps.

Owner (2027-01-01): "Thing to think about that I think we'll need sooner rather than later: a lot of desktop apps expose mcps now. I think we might want a default way to declare them on flatpak so that the OS can know about them and expose them to agents without any setup. Maybe even to 3rd ai apps that have a special permission for it like Claude Desktop. This way we don't need root permissions for an app to go interact with another, it would go through a sort a central broker. Maybe similar to how [we] can expose multiple plugins though a single mcp. Here the OS could expose a single mcp that exposes a codemode with the mcps of all other installed compatible apps."

Key design questions to research and propose (in spec 38 or a companion spec):

- Flatpak MCP declaration format: how a Flatpak app exports its MCP endpoint in app metadata/files (transport: Unix socket, session D-Bus, or sandboxed on-demand launch; schema/metadata fields; how it works cleanly with upstream Flatpak & FlatPort).
- Central OS broker architecture: how the broker (T1928) unifies first-party spec-38 command tables and third-party Flatpak MCP servers behind one permission-enforcing mediator, without requiring root or direct cross-sandbox holes between apps.
- Single unified code-mode MCP endpoint: how the OS exposes one consolidated MCP server with a code-mode / dynamic tool-discovery interface spanning all permitted installed apps (avoiding static context bloat across dozens of apps).
- Third-party AI client access: dedicated opt-in permission/portal (and user-consent UX under D437) so third-party AI apps like Claude Desktop can connect to the OS broker MCP and interact with permitted apps safely with zero manual config.
- Security & lifecycle: per-caller x per-target app authorization, destructive-action confirmations (D437), prompt-injection / network-isolation boundaries, audit log, and handling running vs stopped target apps.

## Done when

- [ ] Proposed Flatpak MCP declaration spec (manifest/metadata location, transport, lifecycle, compatibility with upstream Flatpak and FlatPort) written and reviewed
- [ ] Central OS broker design covers both built-in agents and permission-gated third-party AI apps (e.g. Claude Desktop), enforcing per-app consent and D437 safety boundaries with no root or direct app-to-app sandbox holes
- [ ] Unified single-MCP code-mode gateway design specified (discovering and invoking tools across all permitted installed apps through one endpoint) and open product/UX choices put to the owner

## Log

- 2027-01-01T10:19Z Placed in the OS plan with brick 10, beside T1928: first behind what the M1 laptop needs (images 39 and 40, and the dev environments). The design comes first, as one piece with T1928's, so that there is one broker and not two.
