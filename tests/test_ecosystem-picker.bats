#!/usr/bin/env bats

setup() {
  MOCK_BIN="$(mktemp -d)"
  LOG_FILE="$MOCK_BIN/kitty.log"

  cat <<EOF > "$MOCK_BIN/kitty"
#!/usr/bin/env bash
echo "\$*" >> "$LOG_FILE"
EOF
  chmod +x "$MOCK_BIN/kitty"
}

teardown() {
  rm -rf "$MOCK_BIN"
}

@test "ecosystem-picker.sh exits cleanly when wofi selection is empty" {
  cat <<'EOF' > "$MOCK_BIN/wofi"
#!/usr/bin/env bash
exit 0
EOF
  chmod +x "$MOCK_BIN/wofi"

  PATH="$MOCK_BIN:$PATH" run bash "$BATS_TEST_DIRNAME/../scripts/ecosystem-picker.sh"

  [ "$status" -eq 0 ]
  [ ! -f "$LOG_FILE" ]
}

@test "ecosystem-picker.sh launches kitty with selected ecosystem" {
  cat <<'EOF' > "$MOCK_BIN/wofi"
#!/usr/bin/env bash
echo "arch"
EOF
  chmod +x "$MOCK_BIN/wofi"

  PATH="$MOCK_BIN:$PATH" run bash "$BATS_TEST_DIRNAME/../scripts/ecosystem-picker.sh"

  [ "$status" -eq 0 ]
  grep -q "^-e /usr/local/bin/ecosystem-shell.sh arch$" "$LOG_FILE"
}
