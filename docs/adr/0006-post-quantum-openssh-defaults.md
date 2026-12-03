# 0006. Post-Quantum OpenSSH Defaults with Automatic Fallback

Date: 2026-12-03

## Status

Accepted

## Context

Fedora 45 ships OpenSSH 10.6+, which supports post-quantum hybrid signatures (`ssh-mldsa44-ed25519`) in addition to PQ key exchange (`mlkem768x25519-sha256`). However, major Git forges such as GitHub and Forgejo do not yet accept `ssh-mldsa44-ed25519` user public keys.

## Decision

- Ship OpenSSH client and server drop-ins (`overlay/etc/ssh/ssh_config.d/90-chelipeds-pq.conf` and `overlay/etc/ssh/sshd_config.d/90-chelipeds-pq.conf`) that prefer `ssh-mldsa44-ed25519` while keeping `rsa-sha2-512` and `ssh-ed25519` as automatic fallbacks.
- Order `IdentityFile` entries as `id_mldsa44_ed25519`, `id_rsa`, `id_ed25519`.
- Provide `overlay/usr/local/bin/ssh-keygen-pq.sh` to generate all three keys (`id_mldsa44_ed25519`, 8192-bit `id_rsa` for maximum-size RSA compatibility on GitHub/Forgejo, and `id_ed25519`) in a single command without overwriting existing keys unless `--force` is passed.

## Consequences

- **Positive**: Hosts running OpenSSH 10.6+ negotiate PQ signatures automatically, while GitHub, Forgejo, and older SSH servers continue to work seamlessly without manual per-host config.
- **Negative**: Users who want PQ keys still need to run `ssh-keygen-pq.sh` and upload their fallback public key to forges until forges add `ssh-mldsa44-ed25519` support.
