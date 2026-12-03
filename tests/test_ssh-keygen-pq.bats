#!/usr/bin/env bats

setup() {
  TEST_TMP="$(mktemp -d)"
  export CHELIPEDS_SSH_DIR="$TEST_TMP/ssh"
  export MOCK_LOG="$TEST_TMP/ssh-keygen.log"
  mkdir -p "$TEST_TMP/bin"

  cat >"$TEST_TMP/bin/ssh-keygen" <<'EOF'
#!/usr/bin/env bash
echo "$*" >> "$MOCK_LOG"
file=""
while [[ $# -gt 0 ]]; do
  if [[ "$1" == "-f" ]]; then
    file="$2"
    shift 2
  else
    shift
  fi
done
if [[ -n "$file" ]]; then
  touch "$file" "${file}.pub"
fi
EOF
  chmod +x "$TEST_TMP/bin/ssh-keygen"
  export PATH="$TEST_TMP/bin:$PATH"
}

teardown() {
  rm -rf "$TEST_TMP"
}

@test "ssh-keygen-pq.sh --help prints usage" {
  run "$BATS_TEST_DIRNAME/../overlay/usr/local/bin/ssh-keygen-pq.sh" --help
  [ "$status" -eq 0 ]
  [[ "$output" == *"Usage: ssh-keygen-pq.sh"* ]]
}

@test "ssh-keygen-pq.sh generates all three keys and skips existing ones" {
  run "$BATS_TEST_DIRNAME/../overlay/usr/local/bin/ssh-keygen-pq.sh" --no-passphrase -C "test@chelipeds"
  [ "$status" -eq 0 ]
  [ -f "$CHELIPEDS_SSH_DIR/id_mldsa44_ed25519.pub" ]
  [ -f "$CHELIPEDS_SSH_DIR/id_rsa.pub" ]
  [ -f "$CHELIPEDS_SSH_DIR/id_ed25519.pub" ]
  grep -q -- "-t mldsa44-ed25519" "$MOCK_LOG"
  grep -q -- "-t rsa -b 8192" "$MOCK_LOG"
  grep -q -- "-t ed25519" "$MOCK_LOG"

  run "$BATS_TEST_DIRNAME/../overlay/usr/local/bin/ssh-keygen-pq.sh" --no-passphrase
  [ "$status" -eq 0 ]
  [[ "$output" == *"Skipping existing key"* ]]
}
