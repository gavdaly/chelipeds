#!/usr/bin/env bash
set -euo pipefail

# Generate primary post-quantum (mldsa44-ed25519) and fallback (RSA-8192,
# Ed25519) SSH keys without overwriting existing keys unless --force is given.

SSH_DIR="${CHELIPEDS_SSH_DIR:-$HOME/.ssh}"
COMMENT="${USER:-user}@$(hostname 2>/dev/null || echo localhost)"
FORCE=0
NO_PASSPHRASE=0

usage() {
  cat <<'EOF'
Usage: ssh-keygen-pq.sh [OPTIONS]

Generate primary post-quantum and fallback SSH keys in ~/.ssh:
  1. id_mldsa44_ed25519  (primary hybrid post-quantum)
  2. id_rsa              (8192-bit RSA fallback for GitHub/Forgejo)
  3. id_ed25519          (Ed25519 fallback)

Options:
  -C, --comment TEXT   Key comment (default: user@hostname)
  -f, --force          Overwrite existing keys
      --no-passphrase  Create keys with an empty passphrase
  -h, --help           Show this help message
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    -C|--comment)
      COMMENT="${2:?Missing value for $1}"
      shift 2
      ;;
    -f|--force)
      FORCE=1
      shift
      ;;
    --no-passphrase)
      NO_PASSPHRASE=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

mkdir -p "$SSH_DIR"
chmod 700 "$SSH_DIR"

generate_key() {
  local key_file="$1"
  shift

  if [[ -e "$key_file" && "$FORCE" -ne 1 ]]; then
    echo "Skipping existing key: $key_file (use --force to overwrite)"
    return 0
  fi

  local args=(-f "$key_file" -C "$COMMENT")
  if [[ "$NO_PASSPHRASE" -eq 1 ]]; then
    args+=(-N "")
  fi

  echo "Generating $key_file ..."
  ssh-keygen "$@" "${args[@]}"
}

generate_key "$SSH_DIR/id_mldsa44_ed25519" -t mldsa44-ed25519
generate_key "$SSH_DIR/id_rsa" -t rsa -b 8192
generate_key "$SSH_DIR/id_ed25519" -t ed25519

echo ""
echo "Public keys ready:"
echo "  Primary (PQ):       $SSH_DIR/id_mldsa44_ed25519.pub"
echo "  Fallback (RSA):     $SSH_DIR/id_rsa.pub"
echo "  Fallback (Ed25519): $SSH_DIR/id_ed25519.pub"
