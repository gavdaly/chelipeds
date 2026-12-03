#!/usr/bin/env bats

@test "apply-theme.sh exits non-zero for an unknown theme" {
  run bash "$BATS_TEST_DIRNAME/../scripts/apply-theme.sh" "nonexistent-theme-xyz"

  [ "$status" -eq 1 ]
  [[ "$output" == *"Unknown theme: nonexistent-theme-xyz"* ]]
}
