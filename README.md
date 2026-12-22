# escribo: An Open-Source Skitch Alternative

escribo (formerly Pink Arrows) is a lightweight annotation tool for screenshots: a native desktop app written in Rust on [gpui-ce](https://github.com/gpui-ce/gpui-ce) — a single small binary that starts instantly. It ships for Linux.

Everything runs locally — nothing is stored server-side.

![escribo in Action](assets/readme_gif.gif)

I really loved Skitch. In fact, the pink Skitch arrows and dumbed-down text became a trademark of mine in multiple jobs. In a sea of text on Slack and email, Skitch annotations are a refreshing way to make a single, obvious, and easy to digest point. Since Skitch shut down, I've looked for multiple alternatives that are: Free-ish, have similar styling, and are lightweight (no signin, no server syncing). I didn't find any, and that's how this was born.

## Features

- **Annotate** with arrows, boxes, a highlighter, text labels and emoji
- **Arrow and label styles** — curved arrows (drag the dot in the middle to change the bend) or the classic straight wedge; labels on a solid block of colour (the default), outlined, or plain, in the bundled Inter Display or any installed font
- **Redact** what shouldn't be readable — drag over it and those pixels are scrambled in place, not covered by an overlay
- **Crop** to the part of the screenshot that matters
- **Padding & fill** — add a margin around the shot, on a solid colour or gradient, or leave it transparent
- **Aspect ratio & export size** — frame the output as 16:9, 4:3, 1:1 or 9:16 and export at ½×, 1×, 2× or any width; the choice is remembered between launches
- **Copy to clipboard** (or copy and close the window) or save to disk
- **Presets** — a screenshot style (aspect ratio, export size, padding, fill, watermark) saved under a name and applied in one click from the status bar
- **Profiles** — the global kit: annotation palette, arrow and label style, label font, padding fills, watermark branding and advanced screenshot styling (corner rounding, drop shadow, annotation size), plus the presets built on it. Switch profiles in Preferences; import or export a profile (presets included) or a set of presets as JSON to share with your team
- **Watermark tab** — swap the escribo mark for custom text and colours, or keep the default branding
- **Advanced tab** — fine control over screenshot corner rounding, drop shadow and default annotation size, for teams who want more than the defaults
- Light and dark themes, and a header bar that follows the desktop's window button layout, the way GNOME's own apps do

### Hotkeys

| Key | Action | Key | Action |
| --- | --- | --- | --- |
| `S` | Select | `Ctrl+C` | Copy image to clipboard |
| `A` | Arrow | `Ctrl+Shift+C` | Copy and close the window |
| `B` | Box | `Ctrl+S` | Save to disk |
| `M` | Mark (highlighter) | `Ctrl+V` | Paste an image |
| `R` | Redact (scramble) | `Ctrl+Z` / `Ctrl+Shift+Z` | Undo / redo |
| `T` | Text | `Ctrl+D` | Duplicate selection |
| `E` | Emoji | `Ctrl+A` | Select every annotation |
| `C` | Crop | `Ctrl+,` | Preferences |
| `Delete` | Delete selection | `Ctrl+O` | Open an image |
| `Esc` | Finish a label, close a popover | `Ctrl+0` / `Ctrl+=` / `Ctrl+-` | Fit / zoom in / zoom out |

## Running the desktop app

You need Rust 1.95 or newer and, on Debian/Ubuntu, the libraries gpui links:

```bash
sudo apt-get install -y build-essential pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
  libwayland-dev libx11-dev libxcb-shape0-dev libxcb-xfixes0-dev libxcb-randr0-dev \
  libxcb-xinput-dev libfontconfig-dev libglib2.0-dev libegl1-mesa-dev
cargo run                       # a blank window
cargo run -- path/to/shot.png   # open an image
cargo test
```

The app lives in the system tray. The tray menu lists the five newest screenshots in your `Pictures/Screenshots` folder — click one to annotate it — and can also open a file or paste from the clipboard. By default a new screenshot also opens an annotation window on its own; untick **Open new screenshots automatically** in the tray menu to turn that off. Launching `escribo` again (from the app menu, or `escribo file.png` from a file manager) hands the request to the running instance; `escribo --quit` stops it.

The tray uses the StatusNotifierItem protocol: KDE, Xfce, Cinnamon and most others show it out of the box; stock GNOME needs the AppIndicator extension. Without a tray escribo still stays running, so screenshots keep opening windows. Copying images on Wayland uses `wl-copy` from `wl-clipboard`, which the deb and rpm install with escribo (on RHEL, enable EPEL first) and the Flatpak and snap carry inside; install it yourself when running from source.

If escribo won't start or crashes, the reason is in `~/.local/state/escribo/escribo.log`.

Settings live in `~/.config/escribo/settings.json`, and the tray's auto-open choice in `app.json` beside it — the same files the Electron version wrote, so profiles, presets and that choice carry over. The first-run choice of personal or commercial use, and the 30-day trial's start date, are kept in `license.json` in the same folder.

A paid license is checked with `escriboapp.com/api/license-check` when escribo starts and every hour after (`src/license_check.rs`). It sends only the license ID. Only that API's own "no valid license" answer, a 404 with a matching JSON body, turns the license off; being offline, an outage or any other error changes nothing. Personal and trial copies never check.

### Packaging

```bash
bin/package-linux.sh                  # every format, written to dist/
bin/package-linux.sh deb rpm          # just these
SKIP_BUILD=1 bin/package-linux.sh rpm # reuse target/release/escribo
```

It needs `dpkg-deb`, `rpmbuild`, and `flatpak-builder` with the flathub remote. `bin/package-snap.sh` turns the deb into a snap project for `snapcraft pack`; `build.yml` packs and tests it, and it isn't published yet. The icons the packages install live in [`build/`](build/README.md); the desktop entry, AppStream metadata and Flatpak manifest in [`packaging/linux/`](packaging/linux/).

| OS | Targets |
| --- | --- |
| Linux | deb, rpm and Flatpak, each on x86_64 and arm64 |
| Windows | installer and portable `.exe`, x64 (`bin/package-windows.sh`, needs Inno Setup) |
| macOS | universal `.dmg` (`bin/package-macos.sh`) |

The Windows and macOS builds are unsigned for now: SmartScreen warns on
Windows, and macOS needs right-click > Open on first launch. They are just the
editor: the tray, Screenshots-folder watcher and single-instance handoff in
`src/linux.rs` have only a Linux implementation so far, so on those platforms
escribo quits when its last window closes.

Artifact names are pinned (`escribo-<version>-linux-<arch>.<ext>`) because
the website resolves a download to a release asset by matching the end of its
filename. `<arch>` is `x86_64` or `arm64` in every format, as it has been
since 1.0.0 (`escribo-1.2.3-linux-x86_64.deb`). Renaming one here means
editing the matching `suffix` in `_data/downloads.yml` in
[rathboma/escribo-web](https://github.com/rathboma/escribo-web), and the names
`release.yml` checks for.

## Releasing

Run it from GitHub: **Actions > Release > Run workflow**, and type the tag to
create, such as `v1.0.1` (or `v1.1.0-beta.1` for a prerelease). The run tags
the tip of the branch picked in that dialog (`main` by default), so nothing
has to be bumped or pushed first. Pushing a `v*` tag yourself, as
`bin/make-release.sh` does, runs the same workflow for that tag.

**`release.yml`** then takes it all the way to a public GitHub release:

1. creates the tag and a draft release for it, with generated notes;
2. builds natively on each OS: the **Linux** deb, rpm and Flatpak on x86_64 and
   arm64,
   the **Windows** installer and portable exe, and a universal **macOS** dmg;
3. attaches them all, checks every download is there and publishes the
   release. A tag with a suffix publishes as a prerelease.

The version comes from the tag: every build runs `bin/set-version.sh` first,
so `Cargo.toml` on `main` doesn't need to match. If a run fails, fix it and
run it again with the same tag: an unpublished tag moves to the new commit,
but a published one is never re-tagged.

The website's `/download` page reads the latest published release, so a
version is downloadable the moment step 3 finishes.

`release-published.yml` mirrors a release to the R2 bucket
(`download.escriboapp.com`) and publishes the GPG-signed `.deb`/`.rpm` packages
to the apt/dnf repos at `repo.escriboapp.com`. It is manual-only for now — run
it from the Actions tab once its secrets exist.

`build.yml` checks formatting, runs the tests, builds every Linux package and
the Windows and macOS installers on every PR and every push to `main`, purely as a check — it publishes nothing.

### Auto-update

escribo has no updater of its own. **deb/rpm** installs update through
`apt`/`dnf`: the `build/deb-postinstall` and `build/rpm-postinstall` scripts
register the `repo.escriboapp.com` repo and its signing key at install time.
Releases use those scripts only once the repo is published and the `LINUX_REPO`
variable is set (see [docs/signing.md](docs/signing.md)); until then a new
version is a new download. The **Flatpak**
on a release is a single-file bundle, updated by installing the next one; it
would update by itself once published on Flathub.

### Deploy secrets

`release.yml` needs nothing beyond the built-in `GITHUB_TOKEN`.

`release-published.yml` needs:

- Four R2 (S3-compatible) bucket secrets: `ACCESS_KEY_ID`, `SECRET_ACCESS_KEY`,
  `ENDPOINT_URL`, `BUCKET_NAME`.
- `GPG_PRIVATE_KEY` — the armoured, passphrase-less private key that signs the
  apt/dnf repos. Its public half is committed at `build/escribo.key` and baked
  into the deb/rpm postinstall scripts, so **the signing key must be in place
  before the first stable release** — the repo publish refuses to ship an
  unsigned repo, because installed packages pin `signed-by` / `gpgcheck=1`.


## Contributing

Easiest way to contribute is to toss ideas and features in Github Issues.

If you'd like to contribute with code, clone the repository and see
[Running the desktop app](#running-the-desktop-app). The code is laid out as:

| Path | What |
| --- | --- |
| `src/doc.rs` | the annotations, their geometry, undo history and crop |
| `src/render.rs`, `src/text.rs` | the export renderer (tiny-skia) and the text engine (parley + swash) shared with the editor's labels |
| `src/settings.rs` | settings, profiles and presets, and their import/export files |
| `src/ui/` | the gpui window: stage, toolbar, popovers, preferences |
| `src/linux.rs` | tray, Screenshots watcher, single instance |

## Roadmap / feature requests
- [ ] Hotkey tooltips
- [ ] Improve arrow dragging
- [ ] Line feature (not an arrow, just a line)
