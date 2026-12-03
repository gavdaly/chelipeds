# Show a one-time first-boot reminder on interactive SSH logins until setup is marked complete.
case "$-" in
  *i*)
    if [ -n "${SSH_CONNECTION:-}" ] \
      && [ ! -f /var/lib/consortium/setup-complete ] \
      && [ ! -f "${HOME}/.config/consortium/setup-complete" ]; then
      printf '\nConsortium first-boot setup is not marked complete yet.\n'
      if command -v kxv-firstboot-wizard >/dev/null 2>&1; then
        printf '  Run: sudo kxv-firstboot-wizard\n'
      fi
      printf '  Rex server (optional): rex server install\n'
      printf '  Dismiss this notice:   mkdir -p ~/.config/consortium && touch ~/.config/consortium/setup-complete\n\n'
    fi
    ;;
esac
