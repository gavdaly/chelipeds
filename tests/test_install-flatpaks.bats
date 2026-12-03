#!/usr/bin/env bats

setup() {
  MOCK_BIN="$(mktemp -d)"
  LOG_FILE="$MOCK_BIN/flatpak.log"

  cat <<EOF > "$MOCK_BIN/flatpak"
#!/usr/bin/env bash
echo "\$*" >> "$LOG_FILE"
EOF
  chmod +x "$MOCK_BIN/flatpak"

  export PATH="$MOCK_BIN:$PATH"
}

teardown() {
  rm -rf "$MOCK_BIN"
}

@test "install-flatpaks.sh installs all apps from declarative manifest" {
  CHELIPEDS_FLATPAK_LIST="$BATS_TEST_DIRNAME/../overlay/etc/chelipeds/flatpaks.txt" \
    run bash "$BATS_TEST_DIRNAME/../scripts/install-flatpaks.sh"

  [ "$status" -eq 0 ]
  grep -q "^--system remote-add --if-not-exists flathub " "$LOG_FILE"
  grep -q "^install --system -y --noninteractive flathub org.chromium.Chromium$" "$LOG_FILE"
  grep -q "^install --system -y --noninteractive flathub dev.zed.Zed$" "$LOG_FILE"
  grep -q "^install --system -y --noninteractive flathub md.obsidian.Obsidian$" "$LOG_FILE"
  grep -q "^install --system -y --noninteractive flathub io.typora.Typora$" "$LOG_FILE"
  grep -q "^install --system -y --noninteractive flathub org.gustavoperedo.FontDownloader$" "$LOG_FILE"
}

@test "install-flatpaks.sh fails when manifest is missing" {
  CHELIPEDS_FLATPAK_LIST="$MOCK_BIN/does-not-exist.txt" \
    run bash "$BATS_TEST_DIRNAME/../scripts/install-flatpaks.sh"

  [ "$status" -eq 1 ]
  [[ "$output" == *"Flatpak manifest not found"* ]]
}
