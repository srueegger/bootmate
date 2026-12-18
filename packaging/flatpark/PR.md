# FlatPark PR for Boot Mate

Branch: `add/me.rueegger.bootmate`
Commit subject and PR title: `feat(bootmate): add Boot Mate, autostart manager (me.rueegger.bootmate)`

Row for `docs/reference/upstream-approvals.md` (add in a second commit once
the PR number is known; `NNN` = the PR number):

```
| Boot Mate | `me.rueegger.bootmate` | Approved by construction — submitted and maintained by its own developer ([flatpark#NNN](https://github.com/flatpark/flatpark/pull/NNN)) | 2026-12 |
```

---

## What

Boot Mate (`me.rueegger.bootmate`), a GTK4/libadwaita app that lists, adds,
edits, delays, disables and removes XDG autostart entries. Open source,
GPL-2.0-only.

I am the developer of Boot Mate, and I will maintain this package.

## Packaging

- Download: the official Linux archives from Boot Mate's GitHub releases,
  `BootMate-<version>-linux-x86_64.tar.xz` and `BootMate-<version>-linux-aarch64.tar.xz`.
  Boot Mate's own CI builds them against GNOME 51 from the same build as Boot
  Mate's own Flatpak, and attaches them to every release for this package.
- Runtime: `org.gnome.Platform//51`. GTK and libadwaita come from the runtime.
- The archive holds the unmodified binary, its translations and the licence.
  `apply_extra.sh` unpacks it into `/app/extra`.
- `finish-args` sets `BOOTMATE_LOCALEDIR` (Boot Mate reads it since 51.2),
  because the translations live in the extra-data tree. The wrapper only
  starts the binary from `/app/extra`.
- `resolve-update.sh` reads `releases/latest` and picks the two Linux archives.

## Sandbox

- `--filesystem=xdg-config/autostart:create`: the user's autostart entries,
  the only place Boot Mate writes to.
- `--filesystem=host-etc:ro`: the system-wide entries in `/etc/xdg/autostart`.
- `--filesystem=host-os:ro`: installed applications to pick from, their icons
  and `/usr/share/gnome/autostart`.
- `--filesystem=/var/lib/flatpak/exports/share/icons:ro` and
  `--filesystem=xdg-data/flatpak/exports/share/icons:ro`: icons of installed
  Flatpak apps, read only.
- Wayland with X11 fallback, `--device=dri`, `--share=ipc`. No network, no
  home folder.

These are the same permissions as Boot Mate's own Flatpak. None of them needs
`dangerous_permissions`; `audit-descriptor.mjs` reports no warning.

## Tested

On Ubuntu 26.10 (aarch64, GNOME 51) with the FlatPark scripts:

- `read-descriptor.mjs` and `audit-descriptor.mjs`: pass, no warnings
- `resolve-update.sh`: resolves 51.2 and both archives
- `check-apply-extra.sh me.rueegger.bootmate`: apply_extra OK as root with no capabilities
- `publish.sh --verify` (with `FLATPARK_ALLOW_SHALLOW=1`): built, installed from the local signed repo
- Ran the installed app under Xvfb with `LANG=de_DE.UTF-8`: it starts with German
  texts and lists the user's and the system's autostart entries; adding an entry
  with a custom command and a delay of 3 seconds writes
  `~/.config/autostart/flatpark-test.desktop` on the host with
  `Exec=sh -c "sleep 3; exec /usr/bin/true --flag"`
- After a restart the new entry is listed with its delay; nothing new appeared
  in the home folder

Not tested: the x86_64 build (no x86_64 machine; the pin and size were checked
against the release asset), a real desktop session with a login that starts
the entries.

## Screenshots

From upstream: `screenshots/` in the Boot Mate repository, linked in the metainfo.

## Flathub

Boot Mate is not on Flathub.

## Prior requests

- Boot Mate's own tracker: no Flatpak, Flathub or FlatPark requests.
- Flathub: two submissions by me in February 2026,
  [flathub#7887](https://github.com/flathub/flathub/pull/7887) and
  [flathub#7888](https://github.com/flathub/flathub/pull/7888). Both were closed;
  Flathub did not accept the submission.
