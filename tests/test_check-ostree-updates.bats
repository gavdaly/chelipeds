#!/usr/bin/env bats

setup() {
  SCRIPT="$BATS_TEST_DIRNAME/../overlay/usr/local/bin/check-ostree-updates.sh"
  MOCK_BIN="$(mktemp -d)"
  STATE_DIR="$(mktemp -d)"
  export PATH="$MOCK_BIN:$PATH"
  export CHELIPEDS_STATE_DIR="$STATE_DIR"
}

teardown() {
  rm -rf "$MOCK_BIN" "$STATE_DIR"
}

@test "check-ostree-updates.sh creates flag when bootc update is staged" {
  cat > "$MOCK_BIN/bootc" <<'EOF'
#!/usr/bin/env bash
if [ "${1:-}" = "status" ] && [ "${2:-}" = "--json" ]; then
  echo '{"status":{"staged":{"image":"ghcr.io/gavdaly/chelipeds:latest"}}}'
fi
EOF
  chmod +x "$MOCK_BIN/bootc"

  run bash "$SCRIPT"
  [ "$status" -eq 0 ]
  [ -f "$STATE_DIR/updates-available" ]
  [ -f "$STATE_DIR/bootc-status.json" ]
  [ -f "$STATE_DIR/upgrade-check.txt" ]
}

@test "check-ostree-updates.sh clears flag when no bootc update is staged" {
  touch "$STATE_DIR/updates-available"
  cat > "$MOCK_BIN/bootc" <<'EOF'
#!/usr/bin/env bash
if [ "${1:-}" = "status" ] && [ "${2:-}" = "--json" ]; then
  echo '{"status":{"staged":null}}'
fi
EOF
  chmod +x "$MOCK_BIN/bootc"

  run bash "$SCRIPT"
  [ "$status" -eq 0 ]
  [ ! -f "$STATE_DIR/updates-available" ]
  [ -f "$STATE_DIR/bootc-status.json" ]
}
