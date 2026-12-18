# Fedora bootc image: comparison baseline

This is the first image slice, built on Fedora image mode (bootc) with a Containerfile. It was written before the base moved to a from-source BuildStream build (decision D18 in [specs/open-questions.md](../../specs/open-questions.md)) and is kept as the baseline that the from-source build is measured against. It was also the fallback until that build met its exit criteria (D19); at the checkpoint some criteria were unmet and the from-source base stayed (D109), so it is no longer a fallback.

It is not the product and is not built by CI. What it does, what was measured and what was never run are in [specs/06-build-pipeline.md](../../specs/06-build-pipeline.md).

- `os/` and `tools/` keep their original layout. The scripts find their root relative to themselves, so they run from this folder: `tools/build.sh --arch aarch64`.
- `ci/build.yml` is the GitHub Actions workflow as written. It has never run. It sits here, outside `.github/workflows/`, so that it does not run; its paths assume `os/` and `tools/` at the repository root.

Measured on 2026-12-10, aarch64 only: two from-scratch builds produced identical files in all 69 layers and differed in one string of image metadata, so the image is not yet bit-for-bit identical.
