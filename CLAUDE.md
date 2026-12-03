# Development Notes for Claude Code

## Environment
- Two development hosts: Ubuntu (IDE: RustRover) and macOS (Apple Silicon)
- **Nothing is built on the host.** Builds run in one of two environments, both with GNOME 51 (GTK 4.24, libadwaita 1.10):
  - Ubuntu host: `bootmate-devsystem` Distrobox container (Fedora 45), scripts `scripts/devbox-*.sh`
  - macOS host: `bootmate-dev` Multipass VM (Ubuntu 26.10), scripts `scripts/vm-*.sh`

## App Identity
- App ID: `me.rueegger.bootmate` (domain: rueegger.me)
- Previously was `ch.srueegger.bootmate` - changed for domain verification

## Build System
- Meson + Cargo (Rust edition 2024)
- Dependencies: GTK4 >= 4.24.0, libadwaita >= 1.10.0, glib >= 2.66

### Distrobox workflow
The container definition lives in [.distrobox/bootmate-devsystem.ini](.distrobox/bootmate-devsystem.ini). Thin wrapper scripts in [scripts/](scripts/) execute commands inside the container:

```bash
scripts/devbox-setup.sh            # one-time: create the container (runs dnf upgrade on init)
scripts/devbox-build.sh            # meson compile (debug)
scripts/devbox-build.sh release    # meson compile (release)
scripts/devbox-run.sh              # run the compiled binary
scripts/devbox-flatpak.sh          # local flatpak-builder test build
scripts/devbox-update.sh           # dnf upgrade --refresh inside the box
scripts/devbox-enter.sh            # interactive shell inside the box
```

All test-flatpak state (state dir, OSTree repo, flatpak-builder build dir, per-user flatpak installation) lives under `/var/cache/bootmate-flatpak/` **inside the container** — nothing lands in the host `$HOME`.

Host-side `meson`/`cargo`/`flatpak-builder` invocations are intentionally not used any more.

### Multipass workflow (macOS)
```bash
scripts/vm-setup.sh                # one-time: create the VM, mount the repo, install the toolchain
scripts/vm-build.sh                # meson compile (debug), build dir ~/build inside the VM
scripts/vm-build.sh release        # meson compile (release), build dir ~/build-release inside the VM
scripts/vm-test.sh                 # cargo test + meson test + metainfo validation
scripts/vm-flatpak.sh              # local flatpak-builder test build (state in ~/flatpak inside the VM)
scripts/vm-update.sh               # apt full-upgrade inside the VM
scripts/vm-enter.sh                # interactive shell inside the VM
```

- The repo is mounted at `/home/ubuntu/bootmate`. Build directories must stay outside the mount; `sed -i` and other rename-based tools fail on it.
- The VM has no graphical session. For a UI check run the app under `xvfb-run` and take a screenshot.
- On Apple Silicon the VM is `aarch64`: Flatpaks built there are ARM-only test builds. Published builds (x86_64 and aarch64) come from the GitHub workflow, not from a local machine.

## Distribution
- **Flatpak is the only distribution method** (no DEB, no RPM): the own repository below and FlatPark
- Own Flatpak repository at `https://flatpak.rueegger.dev`
- The repository is shared with other apps (e.g. `me.rueegger.cargo`); branch `stable`
- Published architectures: `x86_64` and `aarch64`
- GPG Key ID: `A597D880A0505622AA55A6CB0718DBE47E8CA409`
- Server: `scifitre@flatpak.rueegger.dev` (cPanel shared hosting, Apache, static files only)

### Publishing a new version
Publishing is done by the GitHub workflow [.github/workflows/flatpak.yml](.github/workflows/flatpak.yml), not from a development machine:

```bash
git tag -a v51.0 -m "Release version 51.0"
git push origin v51.0
```

- Every push to `main` / `release-*` and every pull request runs the tests and builds the Flatpak for both architectures (no publishing).
- A tag `v*` (or a manual run with "publish" ticked) additionally runs the `publish` job. It waits for approval in the `flatpak-publish` environment (Actions → run → "Review deployments").
- The job fetches the current repository from the server, imports and signs both builds, updates the summary and uploads the result. The server holds the only complete copy of the repository.
- Signing key and deploy key are secrets of the `flatpak-publish` environment: `FLATPAK_GPG_PRIVATE_KEY_B64`, `FLATPAK_GPG_PASSPHRASE`, `DEPLOY_SSH_KEY`, `DEPLOY_KNOWN_HOSTS`.
- On tags the `release-assets` job creates the GitHub release as a draft (if it does not exist) and attaches the Linux tarballs `BootMate-<version>-linux-<arch>.tar.xz`. Publishing the draft is a manual step (see [RELEASE.md](RELEASE.md)).

### FlatPark
- Boot Mate is also packaged for [FlatPark](https://flatpark.org) (`flatpark/flatpark`, `registry/me.rueegger.bootmate/`). FlatPark does not build the app: it downloads the Linux tarballs from the GitHub release and unpacks them into `/app/extra`.
- The package files live in [packaging/flatpark/me.rueegger.bootmate/](packaging/flatpark/me.rueegger.bootmate/); keep them in sync with the copy in the FlatPark registry.
- The package manifest sets `BOOTMATE_LOCALEDIR` in `finish-args`, which `src/main.rs` reads before any other translation directory. Do not rename the binary, the tarball layout (`bootmate/bin/bootmate`, `bootmate/share/locale`) or the tarball file names without updating the package.

### Legacy publish script
`~/Sites/flatpak.rueegger.dev/publish.sh bootmate` (Ubuntu host, builds in the Distrobox, x86_64 only) is the old way. **Do not run it as it is:** it uploads its local repository copy with `rsync --delete` and would remove everything the workflow has published since, including the aarch64 builds. It must first be changed to start from the server's state.

### GitHub Pages
- Project website served from `docs/` folder on `main` branch
- Dual-language (DE/EN) with automatic browser detection
- Dark/light mode via `prefers-color-scheme`

## Git Commits
- No traces of Claude/AI must be visible in git commits
- Do NOT use `Co-Authored-By: Claude` or similar AI attribution in commit messages
- Commit messages should look like they were written by a human developer
