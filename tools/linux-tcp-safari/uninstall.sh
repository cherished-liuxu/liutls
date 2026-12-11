#!/bin/sh
# Removes what install.sh added (and the clsact qdisc if nothing else uses it), and restores the
# interface's gso_max_segs if LIUTLS_SINGLE_SEGMENT=1 changed it.
#
#   sudo sh uninstall.sh [interface]
set -eu
dev=${1:-$(ip route get 1.1.1.1 | sed -n 's/.* dev \([^ ]*\).*/\1/p')}
pin=/sys/fs/bpf/liutls
cgroup=$(mount -t cgroup2 | awk 'NR==1 {print $3}')
tc filter del dev "$dev" egress pref 49152 2>/dev/null || true
# Remove the clsact qdisc only if install.sh added it and nothing else uses it.
if [ -e /run/liutls-clsact ] && [ -z "$(tc filter show dev "$dev" egress)" ] &&
    [ -z "$(tc filter show dev "$dev" ingress)" ]; then
    tc qdisc del dev "$dev" clsact 2>/dev/null || true
fi
rm -f /run/liutls-clsact
if [ -e "$pin/sockops_safari" ] && [ -n "$cgroup" ]; then
    bpftool cgroup detach "$cgroup" sock_ops pinned "$pin/sockops_safari" 2>/dev/null || true
fi
# Removing the pins also releases the tcx link, which detaches tc_safari (and only it).
rm -rf "$pin"
if [ -e /run/liutls-gso_max_segs ]; then
    read -r segs_dev segs < /run/liutls-gso_max_segs
    ip link set dev "$segs_dev" gso_max_segs "$segs" && rm -f /run/liutls-gso_max_segs
    echo "gso_max_segs of $segs_dev restored to $segs"
fi
echo "removed from $dev and the sock_ops hook"
