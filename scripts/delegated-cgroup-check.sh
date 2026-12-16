#!/usr/bin/env bash
# Explicitly authorized, empty, already delegated subtree only.
set -euo pipefail
[[ $# == 1 && "${OMEGA_ALLOW_CGROUP_TEST:-}" == YES ]] || exit 77
root=$(realpath -e -- "$1")
[[ "$root" == /sys/fs/cgroup/* && -d "$root" && $(stat -f -c %T "$root") == cgroup2fs ]] || exit 77
[[ -z $(cat "$root/cgroup.procs") ]] || exit 77
for controller in memory pids; do
  grep -qw "$controller" "$root/cgroup.controllers" || exit 77
  grep -qw "$controller" "$root/cgroup.subtree_control" || exit 77
done
# No parent controller changes or process movement.
child="$root/omega-check-$$-$RANDOM"
mkdir -- "$child"
trap 'rmdir -- "$child"' EXIT
[[ -z $(cat "$child/cgroup.procs") ]]
printf '67108864\n' > "$child/memory.max"
printf '32\n' > "$child/pids.max"
[[ $(cat "$child/memory.max") == 67108864 ]]
[[ $(cat "$child/pids.max") == 32 ]]
rmdir -- "$child"
trap - EXIT
echo 'CGROUP_LIMIT_WRITE_READBACK: empty delegated child removed'
