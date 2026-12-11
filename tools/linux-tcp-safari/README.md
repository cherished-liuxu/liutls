# Linux 上的 Safari TCP/IP 指纹（eBPF）

TCP/IP 指纹（p0f / JA4T 读取的 SYN、握手后的 ACK、IP ID）由操作系统内核生成，应用层改不了。
macOS 上 `liutls` 与 Safari 天然一致；Linux 上可以用本目录预编译的 eBPF 程序在出口改写，
让 `liutls` 的 TCP 连接与 macOS Safari 一致。只改写 `liutls` 打了标记的连接，本机其他流量不受影响。

| | macOS Safari 27.2 | Linux 默认 | `liutls` + 本程序 |
|---|---|---|---|
| SYN 窗口 / 窗口缩放 | 65535 / 6 | 64240 / 7 | 65535 / 6 |
| SYN 选项顺序 | MSS,NOP,WS,NOP,NOP,TS,SACK_PERM,EOL,EOL | MSS,SACK_PERM,TS,NOP,WS | 与 macOS 相同 |
| IP ID（DF） | 0 | 递增 | 0 |
| 握手后 ACK 窗口（MSS 1448） | 2059 × 64 | 1024 × 64（6.x）/ 整个接收缓冲区（7.0） | 2059 × 64（前 64 KiB） |
| 大块上传的 IP ID | 0 | 递增 | 0（需 `LIUTLS_SINGLE_SEGMENT=1`，见下） |

QUIC（HTTP/3）的 UDP 包不需要本程序：`liutls` 自己就会像 Safari 一样置 DF、IP ID 为 0。

## 要求

- Linux 6.1 及以上（在 Ubuntu 24.04 / 6.8 上实测），cgroup v2
- root（或 `CAP_NET_ADMIN` + `CAP_BPF`）
- `tc`（iproute2）、`bpftool`、`python3`：`apt install iproute2 python3 linux-tools-common linux-tools-$(uname -r)`

Linux 6.6 及以上，程序挂在网卡的 tcx 出口钩子最前面：即使主机上已有别的 tc 程序（监控 agent、CNI 等），
改写照样生效，那些程序也照常运行；卸载只移除本程序。更早的内核退回为普通 tc 过滤器，
如果网卡上已有会结束分类的过滤器，`install.sh` 会给出警告（此时改写不生效）。

## 使用

```sh
sudo sh install.sh              # 自动选择默认出口网卡；也可指定：sudo sh install.sh eth0
LIUTLS_TCP_MARK=1 python app.py # liutls 给 socket 打标记（SO_MARK 0x4c54，需要 CAP_NET_ADMIN）
sudo sh uninstall.sh            # 卸载
```

`LIUTLS_TCP_MARK` 默认关闭，因为有的主机按防火墙标记做路由。

`sudo LIUTLS_SINGLE_SEGMENT=1 sh install.sh` 会额外把网卡的 `gso_max_segs` 设为 1，让大块上传的每个包
IP ID 都为 0。Linux TCP 总是先组成大包再由网卡或内核切分，切出来的包 IP ID 会递增，所以只关 TSO/GSO 没用。
这个设置对整块网卡的所有 TCP 连接生效，大流量上传会多耗 CPU；`uninstall.sh` 会恢复原值。

## 限制

- 握手后的 ACK 窗口只在收到的前 64 KiB 内按 macOS 的值通告，之后用内核自己的窗口。6.x 内核的初始窗口比 macOS 小，
  内核并不知道这个更大的窗口：如果服务器初始拥塞窗口很大、一次发出超过内核窗口的数据，多出的部分会被丢弃重传。
  常见的初始窗口（10 个分段）不会触发。7.0 内核的初始窗口比 macOS 大，通告得更小没有这个问题。
- 携带数据的 SYN（TCP Fast Open）不改写。

`tcp_safari.bpf.o` 由 CI 编译，发布前会在 GitHub 的 Ubuntu runner 上实际安装，并抓包检查上表各项。
