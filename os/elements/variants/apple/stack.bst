# Everything the Apple Silicon hardware variant adds to the image besides its
# kernel (which rouge/system.bst takes).
#
# Machine-secret keeper (rouge-sep), fingerprint daemon (rouge-fprintd), and
# speaker safety/DSP (Phase 1 / rouge-audio-dsp) elements will be added here
# once their source location is finalized in T302.
kind: stack

depends:
- variants/apple/config.bst
