#!/bin/sh
# Loads tcp_safari.bpf.o: the tc program on the egress of a network interface (default: the one
# routing to the internet) and the sockops program on the root cgroup, so TCP connections liutls
# marks (LIUTLS_TCP_MARK) look like macOS Safari's: SYN option layout, IP ID and the receive
# window advertised after the handshake. Needs root (or CAP_NET_ADMIN + CAP_BPF), bpftool, tc
# and python3 (for the tcx attachment, see tcx_link.py). Idempotent.
#
#   sudo sh install.sh [interface]
#
# Set LIUTLS_SINGLE_SEGMENT=1 to also make bulk uploads send IP ID 0 on every packet, as macOS
# does. Linux TCP always hands the device multi-segment (GSO) packets, which the tc program sees
# before they are split; the split copies get consecutive IP IDs (0, 1, 2, ...) whether the NIC
# (TSO) or the kernel (GSO) splits them, so turning TSO/GSO off does not help. This sets the
# interface's gso_max_segs to 1 so TCP builds one packet per segment: it applies to every TCP
# connection on the interface (opened afterwards) and costs CPU on bulk transfers.
# uninstall.sh restores the previous value.
set -eu
cd "$(dirname "$0")"
dev=${1:-$(ip route get 1.1.1.1 | sed -n 's/.* dev \([^ ]*\).*/\1/p')}
[ -n "$dev" ] || { echo "could not find the egress interface; pass it as an argument" >&2; exit 1; }
pin=/sys/fs/bpf/liutls
cgroup=$(mount -t cgroup2 | awk 'NR==1 {print $3}')
[ -n "$cgroup" ] || { echo "cgroup v2 is not mounted" >&2; exit 1; }

# Remove a previous installation (its tcx link goes with $pin), leaving other programs alone.
tc filter del dev "$dev" egress pref 49152 2>/dev/null || true
[ -e "$pin/sockops_safari" ] && bpftool cgroup detach "$cgroup" sock_ops pinned "$pin/sockops_safari" 2>/dev/null || true
rm -rf "$pin"

# Both programs come from one load so they share the connection map.
bpftool prog loadall tcp_safari.bpf.o "$pin" pinmaps "$pin/maps"
bpftool cgroup attach "$cgroup" sock_ops pinned "$pin/sockops_safari" multi

# tc_safari goes on the tcx egress hook, ahead of any other program there and before all classic
# tc filters (Linux 6.6+), so it runs even when the host already has a tc program that ends
# classification (monitoring agents, CNIs). Without tcx it becomes a classic tc filter.
status=2
if command -v python3 >/dev/null 2>&1; then
    python3 ./tcx_link.py "$pin/tc_safari" "$dev" "$pin/tcx_egress" && status=0 || status=$?
fi
if [ "$status" = 0 ]; then
    mode=tcx
elif [ "$status" = 2 ]; then
    mode=tc
    if ! tc qdisc show dev "$dev" | grep -q clsact; then
        tc qdisc add dev "$dev" clsact
        touch /run/liutls-clsact
    fi
    tc filter add dev "$dev" egress pref 49152 bpf direct-action object-pinned "$pin/tc_safari"
    if tc filter show dev "$dev" egress | grep -v "pref 49152 " | grep -q "pref "; then
        echo "warning: $dev has other egress tc filters that run first; if one of them ends" >&2
        echo "classification (TC_ACT_OK) the rewrite is skipped. Linux 6.6+ (tcx) avoids this." >&2
    fi
else
    echo "attaching to $dev failed" >&2
    exit 1
fi

if [ "${LIUTLS_SINGLE_SEGMENT:-0}" = 1 ]; then
    segs=$(ip -d link show dev "$dev" | sed -n 's/.* gso_max_segs \([0-9]*\).*/\1/p')
    [ -e /run/liutls-gso_max_segs ] || echo "$dev $segs" > /run/liutls-gso_max_segs
    ip link set dev "$dev" gso_max_segs 1
    echo "gso_max_segs of $dev set to 1 (was $segs)"
fi

echo "attached to $dev egress ($mode) and the sock_ops hook of $cgroup:"
bpftool net show dev "$dev"
echo "run liutls with LIUTLS_TCP_MARK=1 (and CAP_NET_ADMIN) to have its connections rewritten"
