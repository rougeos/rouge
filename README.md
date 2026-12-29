# Rouge

A new Linux-based operating system. What it is to be: [specs/00-vision.md](specs/00-vision.md).

## License

The repository is `GPL-3.0-only` ([LICENSE](LICENSE)), with one exception: the app framework in
[kit/](kit) is `MIT OR Apache-2.0` ([kit/LICENSE](kit/LICENSE)), so that an app under any license can
be built on it. What describes an interface is `MIT OR Apache-2.0` too: the services' interface files and
their examples (`os/**/*.varlink`, `os/**/examples.jsonl`) and the compositor's window protocols
(`desktop/compositor/protocols`). So is the library that translates for a Mac's video decoder
(`os/video-translator`), which is loaded into apps. Code of others keeps its own license and notice. Why: [D477](decisions/D477-gpl3-with-permissive-kit-and-cla.md).
