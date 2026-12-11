#!/usr/bin/env python3
"""Attaches a pinned tc program to an interface's tcx egress hook, ahead of other programs.

tcx (Linux 6.6+) runs before classic tc filters, and its programs can hand the packet on to the
next one (TCX_NEXT), so the rewrite runs even when another program already sits on the
interface (classic tc filters stop at the first that returns TC_ACT_OK). The attachment is a
bpf_link pinned at LINK_PIN: removing that file detaches exactly this program, nothing else.

    tcx_link.py PROG_PIN INTERFACE LINK_PIN

Exits with 2 when the kernel has no tcx (the caller then falls back to a classic tc filter).
"""

import ctypes
import errno
import os
import platform
import socket
import sys

SYS_BPF = {"x86_64": 321, "aarch64": 280, "arm64": 280}
BPF_OBJ_PIN = 6
BPF_OBJ_GET = 7
BPF_LINK_CREATE = 28
BPF_TCX_EGRESS = 47
BPF_F_BEFORE = 1 << 3

libc = ctypes.CDLL(None, use_errno=True)


def bpf(cmd: int, attr: ctypes.Array) -> int:
    nr = SYS_BPF[platform.machine()]
    ret = libc.syscall(ctypes.c_long(nr), ctypes.c_int(cmd), attr, ctypes.c_uint(len(attr)))
    if ret < 0:
        err = ctypes.get_errno()
        raise OSError(err, os.strerror(err))
    return ret


def attr_with(fields: list[tuple[int, str, int]]) -> ctypes.Array:
    attr = ctypes.create_string_buffer(128)
    for offset, fmt, value in fields:
        (ctypes.c_uint64 if fmt == "Q" else ctypes.c_uint32).from_buffer(attr, offset).value = value
    return attr


def main() -> None:
    prog_pin, ifname, link_pin = sys.argv[1:4]
    path = ctypes.create_string_buffer(prog_pin.encode())
    prog_fd = bpf(BPF_OBJ_GET, attr_with([(0, "Q", ctypes.addressof(path))]))
    # LINK_CREATE: prog_fd, target_ifindex, attach_type, flags, tcx.relative_fd (0: first).
    try:
        link_fd = bpf(
            BPF_LINK_CREATE,
            attr_with([
                (0, "I", prog_fd),
                (4, "I", socket.if_nametoindex(ifname)),
                (8, "I", BPF_TCX_EGRESS),
                (12, "I", BPF_F_BEFORE),
            ]),
        )
    except OSError as e:
        if e.errno in (errno.EINVAL, errno.EOPNOTSUPP, 524):  # 524: ENOTSUPP
            print(f"no tcx on this kernel ({e.strerror})", file=sys.stderr)
            sys.exit(2)
        raise
    link_path = ctypes.create_string_buffer(link_pin.encode())
    bpf(BPF_OBJ_PIN, attr_with([(0, "Q", ctypes.addressof(link_path)), (8, "I", link_fd)]))
    print(f"attached to tcx egress of {ifname} (first), link pinned at {link_pin}")


if __name__ == "__main__":
    main()
