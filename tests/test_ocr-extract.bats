#!/usr/bin/env bats

setup() {
  SCRIPT="$BATS_TEST_DIRNAME/../scripts/ocr-extract.sh"
  MOCK_BIN="$(mktemp -d)"
  CLIP_LOG="$MOCK_BIN/clip.log"
  NOTIFY_LOG="$MOCK_BIN/notify.log"
  export PATH="$MOCK_BIN:$PATH"
  export CLIP_LOG NOTIFY_LOG

  cat > "$MOCK_BIN/slurp" <<'EOF'
#!/usr/bin/env bash
echo "0,0 100x100"
EOF
  cat > "$MOCK_BIN/grim" <<'EOF'
#!/usr/bin/env bash
touch "$3"
EOF
  cat > "$MOCK_BIN/tesseract" <<'EOF'
#!/usr/bin/env bash
echo "extracted text"
EOF
  cat > "$MOCK_BIN/wl-copy" <<'EOF'
#!/usr/bin/env bash
cat > "$CLIP_LOG"
EOF
  cat > "$MOCK_BIN/notify-send" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >> "$NOTIFY_LOG"
EOF
  chmod +x "$MOCK_BIN/slurp" "$MOCK_BIN/grim" "$MOCK_BIN/tesseract" "$MOCK_BIN/wl-copy" "$MOCK_BIN/notify-send"
}

teardown() {
  rm -rf "$MOCK_BIN"
}

@test "ocr-extract.sh extracts text to clipboard and notifies" {
  run bash "$SCRIPT"
  [ "$status" -eq 0 ]
  [ -f "$CLIP_LOG" ]
  grep -q "extracted text" "$CLIP_LOG"
  [ -f "$NOTIFY_LOG" ]
  grep -q "OCR complete" "$NOTIFY_LOG"
}
