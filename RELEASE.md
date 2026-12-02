# Release & Publishing Guide

Diese Anleitung beschreibt den kompletten Prozess zum Veröffentlichen einer neuen Version von Boot Mate.

---

## 📋 Release-Prozess (Schritt für Schritt)

### 1. Versionsnummer aktualisieren

```bash
./update-version.sh 51.0
```

Das Script aktualisiert automatisch:
- `meson.build`
- `Cargo.toml` (als X.Y.0 für SemVer)
- `po/en.po` und `po/de.po`
- `data/me.rueegger.bootmate.metainfo.xml.in` (Version + Datum)

### 2. Changelog in metainfo.xml.in schreiben

Aktualisiere die Release-Beschreibung in `data/me.rueegger.bootmate.metainfo.xml.in`:

```xml
<release version="51.0" date="2026-XX-XX">
  <description>
    <p>Kurze Beschreibung</p>
    <ul>
      <li>Feature 1</li>
      <li>Bugfix 2</li>
    </ul>
  </description>
</release>
```

### 3. cargo-sources.json aktualisieren

Falls sich Rust-Abhängigkeiten geändert haben (in der Build-Umgebung ausführen,
auf dem Host ist kein Cargo installiert):

```bash
cargo update
python3 flatpak-cargo-generator.py Cargo.lock -o cargo-sources.json
```

`flatpak-cargo-generator.py` stammt aus
[flatpak-builder-tools](https://github.com/flatpak/flatpak-builder-tools) (Ordner `cargo/`).

### 4. Lokal testen

Linux (Distrobox):

```bash
scripts/devbox-build.sh
scripts/devbox-flatpak.sh
```

macOS (Multipass, erzeugt auf Apple Silicon ein ARM-Flatpak):

```bash
scripts/vm-test.sh
scripts/vm-flatpak.sh
```

### 5. Änderungen committen und pushen

```bash
git add .
git commit -m "Bump version to 51.0"
git push
```

Jeder Push auf `main` oder einen `release-*`-Branch und jeder Pull Request
startet den Workflow „Flatpak": Tests sowie Flatpak-Builds für x86_64 und
aarch64. Vor dem Tag sollte dieser Lauf grün sein.

### 6. Tag erstellen und pushen

```bash
git tag -a v51.0 -m "Release version 51.0"
git push origin v51.0
```

### 7. Flatpak veröffentlichen

Der Tag löst die Veröffentlichung aus; lokal ist dafür nichts zu bauen.

1. Gehe zu: https://github.com/srueegger/bootmate/actions
2. Öffne den Lauf zum Tag `v51.0` und warte, bis „Tests" und beide „Build"-Jobs durch sind
3. Klicke auf **"Review deployments"**, wähle `flatpak-publish` und gib frei

Der Job „Publish" holt danach den aktuellen Stand des Repositorys vom Server,
signiert die Builds für x86_64 und aarch64 und lädt alles nach
`flatpak.rueegger.dev` hoch. Kontrolle:

```bash
flatpak remote-ls --arch='*' --columns=application,arch,branch rueegger-dev
```

Ohne neuen Tag lässt sich dasselbe über **"Run workflow"** mit angehaktem
„publish" starten.

Signatur- und Deploy-Schlüssel liegen als Secrets in der GitHub-Umgebung
`flatpak-publish` (`FLATPAK_GPG_PRIVATE_KEY_B64`, `FLATPAK_GPG_PASSPHRASE`,
`DEPLOY_SSH_KEY`, `DEPLOY_KNOWN_HOSTS`).

> **Achtung:** Das frühere `~/Sites/flatpak.rueegger.dev/publish.sh` nicht mehr
> unverändert ausführen. Es lädt seine lokale Kopie mit `rsync --delete` hoch
> und würde damit alles löschen, was der Workflow seither veröffentlicht hat.

### 8. GitHub Release veröffentlichen

Der Job „Release assets" im Lauf zum Tag legt das Release als Entwurf an
(Text aus dem neuesten `<release>` der Metainfo) und hängt die Linux-Archive
`BootMate-<Version>-linux-x86_64.tar.xz` und `…-aarch64.tar.xz` an. Besteht das
Release schon, werden nur die Archive ergänzt.

1. Gehe zu: https://github.com/srueegger/bootmate/releases
2. Öffne den Entwurf `Boot Mate 51.0`, prüfe Text und die beiden Archive
3. Klicke auf **"Publish release"**

### 9. FlatPark

FlatPark (https://flatpark.org) installiert Boot Mate aus den Linux-Archiven
des GitHub-Releases. Die Paketdateien liegen in
`packaging/flatpark/me.rueegger.bootmate/` und als Kopie in
`registry/me.rueegger.bootmate/` im Repository `flatpark/flatpark`.

FlatPark prüft die Releases zweimal täglich und übernimmt eine neue Version
selbst (`resolve-update.sh`). Von Hand ist nur etwas zu tun, wenn sich der
Aufbau des Archivs, der Name der Binärdatei oder die Berechtigungen ändern:
dann die Paketdateien hier anpassen und als Pull Request bei FlatPark
einreichen.

---

## 🎯 Checkliste für Release

- [ ] Versionsnummer aktualisiert (`./update-version.sh X.Y`)
- [ ] Changelog in `metainfo.xml.in` geschrieben
- [ ] `cargo-sources.json` aktualisiert (falls Abhängigkeiten geändert)
- [ ] Lokaler Flatpak-Build erfolgreich
- [ ] Änderungen committed und gepusht
- [ ] Workflow „Flatpak" auf dem Branch grün
- [ ] Tag erstellt und gepusht
- [ ] Veröffentlichung in `flatpak-publish` freigegeben, Lauf grün
- [ ] GitHub Release veröffentlicht, beide Linux-Archive hängen daran
- [ ] FlatPark hat die neue Version übernommen

---

## 🔗 Wichtige Links

- **GitHub Repository:** https://github.com/srueegger/bootmate
- **GitHub Releases:** https://github.com/srueegger/bootmate/releases
- **Flatpak Repository:** https://flatpak.rueegger.dev

---

### Versionierung

Boot Mate folgt dem GNOME-Versionsschema:
- **MAJOR.MINOR** (z.B. 51.0, 51.1)
- MAJOR: GNOME-Version (51 = GNOME 51)
- MINOR: Releases innerhalb des GNOME-Zyklus
