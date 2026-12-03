#!/usr/bin/env bats

setup() {
  SCRIPT="$BATS_TEST_DIRNAME/../scripts/ecosystem-shell.sh"
  MOCK_BIN="$(mktemp -d)"
  export PATH="$MOCK_BIN:$PATH"
}

teardown() {
  rm -rf "$MOCK_BIN"
}

@test "ecosystem-shell.sh list prints available ecosystems" {
  run bash "$SCRIPT" list
  [ "$status" -eq 0 ]
  [[ "$output" == *"arch"* ]]
  [[ "$output" == *"fedora"* ]]
}

@test "ecosystem-shell.sh --help prints usage" {
  run bash "$SCRIPT" --help
  [ "$status" -eq 0 ]
  [[ "$output" == *"Usage: ecosystem-shell.sh"* ]]
}

@test "ecosystem-shell.sh rejects unknown ecosystem" {
  run bash "$SCRIPT" unknown-distro
  [ "$status" -eq 1 ]
  [[ "$output" == *"Unknown ecosystem: unknown-distro"* ]]
}

@test "ecosystem-shell.sh fedora execs login shell with args" {
  cat > "$MOCK_BIN/mock-shell" <<'EOF'
#!/usr/bin/env bash
printf 'ARGS:%s\n' "$*"
EOF
  chmod +x "$MOCK_BIN/mock-shell"

  SHELL="$MOCK_BIN/mock-shell" run bash "$SCRIPT" fedora -c "echo hi"
  [ "$status" -eq 0 ]
  [[ "$output" == *"ARGS:-l -c echo hi"* ]]
}
