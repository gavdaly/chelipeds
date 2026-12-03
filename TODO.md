# TODO: Install Optional Applications in Userspace

This file tracks the installation of optional applications in userspace. These applications were previously considered for inclusion in the base image, but have been moved to userspace installation to avoid system-wide installation issues.

## Development

- [x] Podman Desktop (`io.podman_desktop.PodmanDesktop`)
- [x] Wireshark (`org.wireshark.Wireshark`)
- [x] Zed (`dev.zed.Zed`)
- [x] DevPod (`sh.loft.devpod`)
- [x] Obsidian (`md.obsidian.Obsidian`)
- [x] Typora (`io.typora.Typora`)

## Media

- [x] OBS Studio (`com.obsproject.Studio`)
- [x] DaVinci Resolve (Not available on Flathub)
- [x] Blender (`org.blender.Blender`)

## Browsers

- [x] Epiphany (`org.gnome.Epiphany`)
- [x] Firefox (`org.mozilla.firefox`)
- [x] Chromium (`org.chromium.Chromium`)
- [x] Flow Browser (`org.flow_browser.Flow`)

## System & Utilities

- [x] Bazaar (`io.github.kolunmi.Bazaar`)
- [x] Warehouse (`io.github.flattool.Warehouse`)
- [x] Spider (`io.github.zaedus.spider`)
- [x] PulseAudio Volume Control (`org.pulseaudio.pavucontrol`)
- [x] Helvum (`org.pipewire.Helvum`)
- [x] Syncthing-GTK (`me.kozec.syncthingtk`)

## Deferred

- [ ] Optional Bcachefs data volume mounted at `/data` — deferred until Bcachefs support matures on Fedora (see `docs/13-future-development.md`)
