# Quick setup

The shared UI offers a two-step guide on a fresh installation. Existing installations keep their preferences and can open it under Settings > General > Quick setup. Selecting a profile only changes a draft; Finish saves it. Cancel keeps the original preferences and dismisses automatic setup. A failed save leaves the guide open for retry.

Profiles are ordinary settings applied by `kritzel_core::setup::Profile`, not separate editors or feature gates. Every option remains independently editable. Existing notebooks are not converted.

| Setting | OneNote starting point | Goodnotes starting point |
| --- | --- | --- |
| Interface | Ribbon | Blue tool header and floating tool options |
| Notebook navigation | Sections and pages | Documents sidebar and optional page overview |
| New notebooks | Endless, anchored at top left | Paper pages, continuous scroll |
| Selection controls | Top bar | Near selected object |
| Library | List, uniform previews | Cards, page-format previews |
| Saved pens | Shown | Hidden initially |

Step two exposes notebook type, canvas bounds or page navigation, toolbar/navigation visibility, saved pens and pen-only drawing. Pen-only drawing retains the user's current default rather than forcing a tablet setting on desktop users. Both profiles retain Kritzel's drawing, text, selection, PDF and learning tools.

## Reference behavior

- [Microsoft OneNote navigation](https://support.microsoft.com/en-us/onenote/onenote-help-and-learning/navigate-your-notes-with-onenote): notebooks, sections and pages inform the Ribbon profile's navigation.
- [Goodnotes interface](https://support.goodnotes.com/hc/en-us/articles/13682253498767-Improved-User-Interface): writing toolbar, tool options and contextual selection inform the paper-oriented profile.

These are familiar starting workflows using Kritzel's existing features; they do not promise feature parity with either product.

## Persistence and validation

`quickSetupCompleted` is a local top-level config marker, outside portable notebook settings. Missing marker in an existing config object means completed; fresh absent config means not completed. Unknown settings and config fields are retained. Reopening the guide is always possible.

Core tests cover both profiles, preservation of unrelated preferences and serialization. Shared UI tests cover migration, draft isolation and rendering both steps at desktop, tablet and small window sizes. The ignored `setup::tests::guide_snapshots` test renders GPU images into `target/onenote-qa`; run it alone with `--ignored --test-threads=1`.

Windows validation: debug application built; 658 core unit tests passed (three ignored); three setup UI tests, the explicit GPU snapshot test and the shared UI style guard passed. Clippy for core, FFI and desktop with all targets and warnings denied completed successfully (pre-existing dependency/manifest warnings remain). The full shared UI unit suite reports 676 passed, 153 ignored and two failed Git-sync tests. The local clone test reports an MSYS `NtCreateDirectoryObject` access denial in the Windows sandbox; the initial Git push test reports upload failure. Those Git paths were not modified by this feature.

The wizard uses shared tablet controls and scrolls within small windows. No drawing/input/rendering path was changed; setup blocks editing while open and adds only an inactive optional-state check during normal use. Android, iPad and Linux builds/device interaction remain unverified locally.

## Goodnotes view and pending commands

Select Goodnotes under General > Appearance > Layout, or select its profile during quick setup. The Goodnotes settings card appears only while this view is selected. Switching views keeps separate choices for library layout, page navigation, tool presets, pen-only drawing and eraser options. Both views use the same notebook files.

The reference library shows a Documents sidebar, colored folders, notebook previews and a New menu. On narrow windows the sidebar becomes a menu. The editor has a blue tool header and a floating row for the active tool. Pen widths, palettes, lasso filters, pixel and stroke erasing, tape, page creation and exports use the corresponding Kritzel commands.

Pending entries visible in the UI include Shared, Marketplace, precision eraser, handwriting spell checking, Goodnotes AI, Image Playground, stickers/GIF search and external display mirroring. They are disabled. Pen-tip sharpness, roundness and per-pen stabilization are marked in the pen menu. Collaboration links and Goodnotes-format export are marked in the sharing menu. Image insertion opens the existing Kritzel picker; the recent-photo gallery remains pending.
