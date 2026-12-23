---
id: T603
title: Package aurora-silicon/libva-v4l2_request for Apple Silicon hardware video decode/encode
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T03:21Z
---

## Goal

Package upstream aurora-silicon/libva-v4l2_request (GPL-3.0) as a pinned from-source BuildStream element under os/elements/variants/apple/ so rougeos/rouge remains 100% MIT (D122, D195).

Enables VA-API hardware video decode and encode on the Apple Video Decoder (H.264, HEVC, VP9, AV1, ProRes) including zero-copy AV1 film grain synthesis.

## Done when

- [ ] os/elements/variants/apple/libva-v4l2-request.bst pinned by commit, built locally in BuildStream, and green in variant=apple CI with zero generic cache keys moved
- [ ] Bare-metal M1 verifies VA-API hardware decode (H.264/HEVC/AV1) via vainfo and real video playback with AVD firmware loaded
