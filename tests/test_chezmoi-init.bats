#!/usr/bin/env bats

setup() {
  MOCK_BIN="$(mktemp -d)"
  LOG_FILE="$MOCK_BIN/chezmoi.log"

  cat <<EOF > "$MOCK_BIN/chezmoi"
#!/usr/bin/env bash
echo "\$*" >> "$LOG_FILE"
EOF
  chmod +x "$MOCK_BIN/chezmoi"
}

teardown() {
  rm -rf "$MOCK_BIN"
}

@test "chezmoi-init.sh forwards arguments to chezmoi init --apply" {
  PATH="$MOCK_BIN:$PATH" run bash "$BATS_TEST_DIRNAME/../scripts/chezmoi-init.sh" "https://example.com/dotfiles.git"

  [ "$status" -eq 0 ]
  grep -q "^init --apply https://example.com/dotfiles.git$" "$LOG_FILE"
}
