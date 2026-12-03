#!/usr/bin/env bats

setup() {
  SCRIPT="$BATS_TEST_DIRNAME/../scripts/reminder.sh"
  MOCK_BIN="$(mktemp -d)"
  NOTIFY_LOG="$MOCK_BIN/notify.log"
  export PATH="$MOCK_BIN:$PATH"
  export NOTIFY_LOG

  cat > "$MOCK_BIN/sleep" <<'EOF'
#!/usr/bin/env bash
exit 0
EOF
  cat > "$MOCK_BIN/notify-send" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >> "$NOTIFY_LOG"
EOF
  chmod +x "$MOCK_BIN/sleep" "$MOCK_BIN/notify-send"
}

teardown() {
  rm -rf "$MOCK_BIN"
}

@test "reminder.sh exits 2 with usage when missing arguments" {
  run bash "$SCRIPT" 5
  [ "$status" -eq 2 ]
  [[ "$output" == *"Usage: reminder.sh MINUTES MESSAGE"* ]]
}

@test "reminder.sh prints confirmation and triggers notification" {
  run bash "$SCRIPT" 10 "Check build"
  [ "$status" -eq 0 ]
  [[ "$output" == *"Reminder set for 10 minutes: Check build"* ]]
  for _ in 1 2 3 4 5; do
    [ -f "$NOTIFY_LOG" ] && break
    /bin/sleep 0.1
  done
  [ -f "$NOTIFY_LOG" ]
  grep -q "Check build" "$NOTIFY_LOG"
}
