# syntax=docker/dockerfile:1
FROM rust:1-slim AS chelipeds-ctl-builder
WORKDIR /src
COPY overlay/usr/share/chelipeds/commands.json /src/overlay/usr/share/chelipeds/commands.json
COPY tools/chelipeds-ctl/ /src/tools/chelipeds-ctl/
RUN cargo build --release --manifest-path /src/tools/chelipeds-ctl/Cargo.toml

FROM quay.io/fedora/fedora-bootc:45
LABEL org.opencontainers.image.title="Chelipeds (Niri Dev)" org.opencontainers.image.version="45"
COPY overlay/etc/yum.repos.d/rex.repo /etc/yum.repos.d/rex.repo
COPY overlay/etc/yum.repos.d/defined-net.repo /etc/yum.repos.d/defined-net.repo
RUN dnf -y upgrade \
  && dnf -y install \
  niri waybar wofi mako swaylock swaybg swayidle greetd tuigreet grim slurp wl-clipboard wf-recorder cliphist tesseract tesseract-langpack-eng libnotify \
  btrfs-progs grub2-efi-x64 shim-x64 plymouth plymouth-theme-spinner \
  linux-firmware NetworkManager-wifi pipewire wireplumber pipewire-pulseaudio brightnessctl zram-generator-defaults \
  xdg-desktop-portal-wlr xdg-desktop-portal-gtk kitty jetbrains-mono-fonts \
  podman podman-compose buildah skopeo crun toolbox distrobox bubblewrap socat \
  mosh rex dnclient gh selinux-policy-targeted firewalld flatpak curl wget jq rsync chezmoi age openssh-server NetworkManager-tui bluez blueman gnome-keyring lxqt-policykit \
  google-noto-sans-fonts google-noto-sans-cjk-fonts google-noto-emoji-fonts \
  && arch="$(uname -m)" \
  && case "$arch" in \
       x86_64) hex_arch="x64" ;; \
       aarch64) hex_arch="arm64" ;; \
       *) echo "Unsupported architecture for Hex: $arch" >&2; exit 1 ;; \
     esac \
  && curl -fsSL "https://anoma.ly/hex/download/linux-${hex_arch}-rpm" -o /tmp/hex.rpm \
  && curl -fsSL "https://github.com/getsops/sops/releases/download/v3.13.3/sops-3.13.3-1.${arch}.rpm" -o /tmp/sops.rpm \
  && dnf -y install /tmp/hex.rpm /tmp/sops.rpm \
  && rm -f /tmp/hex.rpm /tmp/sops.rpm \
  && dnf clean all
COPY --from=chelipeds-ctl-builder /src/tools/chelipeds-ctl/target/release/chelipeds /usr/local/bin/chelipeds
COPY overlay/ /
COPY config/ /etc/skel/.config/
COPY scripts/ /usr/local/bin/
COPY systemd/ /etc/systemd/system/
COPY bootc-config.json /etc/chelipeds/bootc-config.json
RUN mkdir -p /var/home /etc/systemd/user/default.target.wants /etc/systemd/user/graphical-session.target.wants /etc/systemd/system/multi-user.target.wants \
  && chmod 755 /var/home \
  && find /usr/local/bin /usr/local/libexec -type f -exec chmod +x {} + \
  && cp /etc/systemd/system/cliphist.service /etc/systemd/user/cliphist.service \
  && cp /etc/systemd/system/update-tools.timer /etc/systemd/user/update-tools.timer \
  && cp /etc/systemd/system/update-tools.service /etc/systemd/user/update-tools.service \
  && cp /etc/systemd/system/swaylock-suspend.service /etc/systemd/user/swaylock-suspend.service \
  && cp /etc/systemd/system/chelipeds-update-notify.service /etc/systemd/user/chelipeds-update-notify.service \
  && ln -sf /etc/systemd/user/cliphist.service /etc/systemd/user/default.target.wants/cliphist.service \
  && ln -sf /etc/systemd/user/update-tools.timer /etc/systemd/user/default.target.wants/update-tools.timer \
  && ln -sf /etc/systemd/user/chelipeds-update-notify.service /etc/systemd/user/default.target.wants/chelipeds-update-notify.service \
  && ln -sf /etc/systemd/user/waybar.service /etc/systemd/user/graphical-session.target.wants/waybar.service \
  && ln -sf /etc/systemd/user/mako.service /etc/systemd/user/graphical-session.target.wants/mako.service \
  && ln -sf /etc/systemd/user/swaybg.service /etc/systemd/user/graphical-session.target.wants/swaybg.service \
  && ln -sf /etc/systemd/user/swayidle.service /etc/systemd/user/graphical-session.target.wants/swayidle.service \
  && ln -sf /etc/systemd/user/hex-ptt.service /etc/systemd/user/graphical-session.target.wants/hex-ptt.service \
  && ln -sf /etc/systemd/system/install-flatpaks.service /etc/systemd/system/multi-user.target.wants/install-flatpaks.service \
  && systemctl enable greetd.service fstrim.timer btrfs-scrub.timer \
  && systemctl set-default graphical.target \
  && systemctl disable sshd.service \
  && plymouth-set-default-theme spinner \
  && KVER="$(basename "$(find /usr/lib/modules -mindepth 1 -maxdepth 1 -type d | sort -V | tail -n 1)")" \
  && dracut --no-hostonly --force --kver "$KVER" "/usr/lib/modules/${KVER}/initramfs.img" \
  && flatpak --system remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo \
  && bootc container lint
ENV PATH="/root/.cargo/bin:/root/.local/bin:${PATH}"
