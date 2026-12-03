#!/usr/bin/env bats

@test "check-ostree-updates.sh runs without errors" {
  run "$BATS_TEST_DIRNAME/../overlay/usr/local/bin/check-ostree-updates.sh"
  [ "$status" -eq 0 ]
}
