#!/usr/bin/env bats

setup() {
  SCRIPT="$BATS_TEST_DIRNAME/../scripts/notify-update-on-login.sh"
  MOCK_BIN="$(mktemp -d)"
  NOTIFY_LOG="$MOCK_BIN/notify.log"
  export PATH="$MOCK_BIN:$PATH"
  export NOTIFY_LOG

  cat > "$MOCK_BIN/notify-send" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >> "$NOTIFY_LOG"
EOF
  chmod +x "$MOCK_BIN/notify-send"
}

teardown() {
  rm -rf "$MOCK_BIN"
}

@test "notify-update-on-login.sh sends notification when update is staged" {
  cat > "$MOCK_BIN/bootc" <<'EOF'
#!/usr/bin/env bash
echo '{"status":{"staged":{"image":"ghcr.io/gavdaly/chelipeds:latest"}}}'
EOF
  chmod +x "$MOCK_BIN/bootc"

  run bash "$SCRIPT"
  [ "$status" -eq 0 ]
  [ -f "$NOTIFY_LOG" ]
  grep -q "Chelipeds update ready" "$NOTIFY_LOG"
}

@test "notify-update-on-login.sh stays silent when no update is staged" {
  cat > "$MOCK_BIN/bootc" <<'EOF'
#!/usr/bin/env bash
echo '{"status":{"staged":null}}'
EOF
  chmod +x "$MOCK_BIN/bootc"

  run bash "$SCRIPT"
  [ "$status" -eq 0 ]
  [ ! -f "$NOTIFY_LOG" ]
}
