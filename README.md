# `liutls`

高性能 **Safari 全栈指纹模拟 HTTP & WebSocket 客户端**（支持 TLS 1.2/1.3 + HTTP/2 + HTTP/3 + WebSocket），在 Python 侧提供 **兼容 `requests` 主流 API 的接口**（支持 `Session`、`mTLS cert`、`mount`/`adapters`、`prepare_request`/`send` 及对等的异步高并发 `AsyncSession`）。

支持通过 **PyPI 一键 `pip install liutls`** 或下载本仓库 `wheels/` 目录的预编译二进制包安装，覆盖 **macOS / Linux / Windows** 与 **Python 3.9 – 3.14**（`abi3-py39` 单包跨版本通用），开箱即用，无需本地配置编译环境。

---

## 一、快速安装

### 方式 1：从 PyPI 直接安装（推荐）

```bash
pip install liutls
```

### 方式 2：从本仓库 `wheels/` 离线安装

如需离线部署，可从本仓库 `wheels/` 目录按平台选择对应的 `.whl` 文件安装：

| 操作系统与架构 | 对应 Wheel 文件名模式 | Python 版本 |
| :--- | :--- | :--- |
| **macOS Apple Silicon (arm64)** | `liutls-*-cp39-abi3-macosx_*_arm64.whl` | Python 3.9 – 3.14 |
| **Linux x86_64 (manylinux)** | `liutls-*-cp39-abi3-manylinux_*_x86_64.whl` | Python 3.9 – 3.14 |
| **Linux aarch64 (manylinux)** | `liutls-*-cp39-abi3-manylinux_*_aarch64.whl` | Python 3.9 – 3.14 |
| **Windows x86_64** | `liutls-*-cp39-abi3-win_amd64.whl` | Python 3.9 – 3.14 |

```bash
# 克隆仓库后直接安装对应平台的预编译包（以 macOS arm64 为例）
pip install wheels/liutls-*-macosx_*_arm64.whl

# Linux x86_64
pip install wheels/liutls-*-manylinux_*_x86_64.whl

# Linux aarch64
pip install wheels/liutls-*-manylinux_*_aarch64.whl

# Windows x86_64
pip install wheels\liutls-*-win_amd64.whl
```

验证安装：

```bash
python3 -c "import liutls; print(liutls.__version__, liutls._core.list_presets())"
```

---

## 二、实测对比说明

### 1. 真实 macOS Safari / WebKit vs `liutls` 指纹 100% 字节级对照

在 macOS 27.2 上直接采集真实 Safari / WebKit 网络栈（`WKWebView` / `com.apple.WebKit.Networking`）分别访问本地抓包探针与公网 `https://tls.peet.ws/api/all`，与 `liutls`（`safari_26_macos` / `safari_18_4_macos` / `safari_18_4_ios`）逐字段比对结果如下：

| 指纹维度 | 真实 macOS Safari / WebKit 实测值 | `liutls`（`safari_26_macos`）实测值 | 一致性 |
| :--- | :--- | :--- | :---: |
| **`JA3`** | `ecdf4f49dd59effc439639da29186671` | `ecdf4f49dd59effc439639da29186671` | **100% 完全一致** |
| **`JA3 String`** | `771,4866-4867-4865-49196-49195-52393-49200-49199-52392-49162-49161-49172-49171-157-156-53-47-49160-49170-10,0-23-65281-10-11-16-5-13-18-51-45-43-27,4588-29-23-24-25,0` | *完全相同* | **100% 完全一致** |
| **`JA4`** | `t13d2013h2_a09f3c656075_7f0f34a4126d` | `t13d2013h2_a09f3c656075_7f0f34a4126d` | **100% 完全一致** |
| **`JA4_r`** | `t13d2013h2_000a,002f,0035,009c,009d,1301,1302,1303,c008,c009,c00a,c012,c013,c014,c02b,c02c,c02f,c030,cca8,cca9_0005,000a,000b,000d,0012,0017,001b,002b,002d,0033,ff01_0403,0804,0401,0503,0805,0805,0501,0806,0601,0201` | *完全相同* | **100% 完全一致** |
| **`JA4_ro`** | `t13d2013h2_1302,1303,1301,c02c,c02b,cca9,c030,c02f,cca8,c00a,c009,c014,c013,009d,009c,0035,002f,c008,c012,000a_0000,0017,ff01,000a,000b,0010,0005,000d,0012,0033,002d,002b,001b_0403,0804,0401,0503,0805,0805,0501,0806,0601,0201` | *完全相同* | **100% 完全一致** |
| **`Akamai H2`** | `2:0;3:100;4:2097152;9:1\|10420225\|0\|m,s,a,p` | `2:0;3:100;4:2097152;9:1\|10420225\|0\|m,s,a,p` | **100% 完全一致** |
| **公网 `tls.peet.ws`** | `ja3_hash` / `ja3` / `ja4` / `ja4_r` / `akamai_fingerprint` | *5 项全部逐字符一致* | **100% 完全一致** |

> 每次跨平台构建发布前，CI 都会在 **macOS、Linux (x86_64 / aarch64)、Windows (x86_64)** 上分别安装对应 `.whl` 并执行指纹门禁，确保多平台发出的 Safari TLS / HTTP/2 字节完全一致。

### 2. 真实公网并发性能对比：100 并发请求 `https://www.baidu.com/` 100 次 vs 原生 `requests`

同机实测对比 `liutls.AsyncSession`、`liutls.Session`（100 线程）与标准 Python `requests.Session`（`HTTPAdapter(pool_connections=100, pool_maxsize=100)`，100 线程），超时均设为 `timeout=(5.0, 15.0)`：

| 测试阶段 | 客户端 | 总耗时 | 吞吐 (req/s) | 成功率 | 平均响应体大小 | 延迟 `p50 / p95 / max` | FD 净增量 |
| :--- | :--- | ---: | ---: | :--- | ---: | :--- | ---: |
| **冷启动 100×100** | **`liutls.AsyncSession`** | **391.7 ms** | **255.3** | `100/100` | 24,239 B | `233.5 / 292.5 / 357.9 ms` | `+8` *(首启运行时)* |
| **冷启动 100×100** | `requests.Session (100T)` | 252.3 ms | 396.4 | `100/100` | **2,443 B** *(拦截简页)* | `168.1 / 229.3 / 246.8 ms` | `+0` |
| **热池 100×100** | **`liutls.Session (100T)`** | **542.0 ms** | **184.5** | **`100/100`** | **654,875 B** *(65.5 MB 完整首页)* | `363.1 / 472.6 / 532.2 ms` | **`+0`** |
| **热池 100×100** | **`liutls.AsyncSession`** | **962.7 ms** | **103.9** | **`100/100`** | **720,845 B** *(72.1 MB 完整首页)* | `383.0 / 502.7 / 918.9 ms` | **`+0`** |
| **热池 100×100** | `requests.Session (100T)` | 1,326.2 ms | 75.4 | `100/100` | **2,443 B** *(拦截简页)* | `153.2 / 208.0 / 1181.1 ms` | `+86` |

**对比结论**：
- 标准 `requests` 被识别为非浏览器请求，仅收到 2.4 KB 拦截简页；而 `liutls` 以真实 Safari 指纹稳定获取 **650–720 KB 完整百度首页 HTML**（100 次累计传输 **65–72 MB**）。
- 即使传输数据量高出 **270 倍**，`liutls` 在热池并发下总耗时仍比标准 `requests` **快 1.4×–2.4×**，且连接释放后文件描述符净增量为 **`+0`**。

### 3. 高并发稳定性、零漂移与零泄漏实测摘要

- **500 并发 HTTP/2 压测（5 波 × 100 并发）**：`500/500` 成功，`0` 失败、`0` 超时，`p50 = 16.96 ms`，`p95 = 26.59 ms`，`p99 = 30.97 ms`。
- **混合多 Profile 并发零指纹漂移**：同一 `AsyncSession` 同时并发请求 `safari_17_5_macos`、`safari_18_4_macos`、`safari_26_macos`（120 次握手抽检），**`tls_mismatches = 0`**，无任何跨 Profile 串味。
- **高并发数据完整性校验**：120 路并发 32–56 KB 缓冲 + 流式响应（每路独立 `X-Req-Id` 与 SHA-256 校验），**`data_corruptions = 0`**，无截断、无乱序、无丢包；25 路并发 QUIC/HTTP3 握手 100% 完成。
- **中途取消与废弃流回收**：60 路慢速流中途 `task.cancel()` + 20 个未显式 `.close()` 的流式响应经 GC 回收 + 16 线程共享 `Session`（160 次请求）+ 100 次会话创建销毁，压测前后打开文件描述符 **`16 -> 16 (delta = +0)`**，无句柄泄漏。

### 4. Safari TLS 指纹动态变化与生命周期说明

1. **为什么 Safari 的 JA3 / JA4 在全新建连时是固定的（与 Chrome 的区别）？**
   - Chrome 110+ 每次握手会随机打乱 TLS 扩展顺序，导致 JA3 每次变化；而**真实 Safari 始终保持严格固定的扩展顺序**，仅随机变化 GREASE 值（而 JA3 / JA4 规范会自动过滤 GREASE）。
   - 因此，同一版本 Safari 在全新建连时保持固定 JA3 / JA4 才是真实特征；若强行随机打乱扩展顺序，反而会暴露为假 Safari。
2. **哪些情况下会按真实 Safari 流程自动动态变化？**
   - **5 个 GREASE 槽位每次握手自动随机化**（密码套件、扩展、Supported Groups、Key Share、Supported Versions）。
   - **TLS 1.3 PSK 会话复用**：在同一 `Session` / `AsyncSession` 内，首次建连不携带 `pre_shared_key (41)`；收到服务端 `NewSessionTicket` 后，后续新建连接会自动在扩展最末位携带 `pre_shared_key (41)`（可通过 `resp.tls_info.resumed == True` 观察）。
   - **HTTP/2 $\rightarrow$ HTTP/3 自动升级**：默认 `http_version="auto"` 下命中 `Alt-Svc` 自动通过 200ms Happy Eyeballs 切到 QUIC / HTTP/3（ALPN 变为 `h3`），UDP 不通时自动无感回退 HTTP/2。
   - **地址与重定向上下文变化**：访问域名携带 SNI（扩展 `0`），直连 IP 自动省略 SNI；发生重定向时自动动态更新 `Sec-Fetch-Site`。
3. **实战建议与当前边界**
   - 推荐优先复用 `Session` / `AsyncSession` 以完整复现「首次握手 $\rightarrow$ 连接池复用 $\rightarrow$ PSK 二次恢复 / H3 升级」的真实 Safari 生命周期（顶层 `liutls.get()` 每次为独立新会话，不保留 Session Ticket）；多账号轮换可通过 `impersonate=` 切换不同 Safari 版本预设。
   - **当前边界**：暂未自动启用 ECH（Encrypted Client Hello）与 TLS 1.3 0-RTT `early_data (42)`。

---

## 三、使用指南

更多完整可运行示例请直接查看本仓库 [`demo/`](./demo/) 目录：
- [`demo/01_basic_safari_tls.py`](./demo/01_basic_safari_tls.py)：`import liutls as requests` 快速入门与指纹检测
- [`demo/02_async_concurrency.py`](./demo/02_async_concurrency.py)：`AsyncSession` 高并发与异步背压流式下载
- [`demo/03_proxy_verify_redirects.py`](./demo/03_proxy_verify_redirects.py)：代理、零 UDP 泄漏守卫、证书校验、重定向与原位请求头融合
- [`demo/04_custom_profile.py`](./demo/04_custom_profile.py)：多版本 Safari 预设切换与 `SafariProfile.override()` 深度微调
- [`demo/05_websocket.py`](./demo/05_websocket.py)：Safari TLS 同步 `WebSocket` 与异步 `AsyncWebSocket` 通信示例

### 1. 零改动替换 `requests`

```python
import liutls as requests

# 默认使用 safari_18_4_macos 指纹，http_version="auto"
r = requests.get(
    "https://httpbin.org/get",
    params={"page": 1},
    timeout=(5.0, 15.0),
)
r.raise_for_status()
print(r.status_code, r.http_version)  # 200 'HTTP/2' / 'HTTP/3' / 'HTTP/1.1'
print(r.tls_info)                     # TlsInfo(version='TLSv1.3', cipher=..., pq_group='X25519MLKEM768', resumed=False, alpn='h2', ...)
print(r.json())

# POST JSON / 表单 / 文件上传与 requests 完全一致
r_json = requests.post("https://httpbin.org/post", json={"user": "alice"})
r_form = requests.put("https://httpbin.org/put", data={"k": "v"})
r_file = requests.post(
    "https://httpbin.org/post",
    files={"file": ("hello.txt", b"hello liutls", "text/plain")},
)
```

### 2. 内置 Safari 预设与细粒度微调

| 预设名称 | 别名 | 后量子 `key_share` | 证书压缩 | HTTP/2 Akamai 指纹 |
| :--- | :--- | :--- | :--- | :--- |
| `safari_17_5_macos` | `safari_17_5`, `safari17_5` | 关闭 (`[X25519]`) | `zlib` | `2:0;4:4194304;3:100\|10485760\|0\|m,s,p,a` |
| `safari_18_4_macos` | `safari`, `safari_18_4`（**默认**） | 开启 (`[X25519MLKEM768, X25519]`) | `zlib` | `2:0;3:100;4:2097152;9:1\|10420225\|0\|m,s,a,p` |
| `safari_18_4_ios` | `safari18_4_ios` | 开启 (`[X25519MLKEM768, X25519]`) | `zlib` | `2:0;3:100;4:2097152;9:1\|10420225\|0\|m,s,a,p` |
| `safari_26_macos` | `safari_26`, `safari26` | 开启 (`[X25519MLKEM768, X25519]`) | `zlib` | `2:0;3:100;4:2097152;9:1\|10420225\|0\|m,s,a,p` |

```python
from liutls import Session, SafariProfile, TlsSpec, Http2Spec, Http3Spec

profile = SafariProfile.from_preset("safari_26_macos").override(
    tls=TlsSpec(enable_post_quantum=True, cert_compression=["zlib"]),
    http2=Http2Spec(
        settings=[(2, 0), (3, 100), (4, 2097152), (9, 1)],
        initial_window_update=10420225,
        pseudo_header_order=["method", "scheme", "authority", "path"],
    ),
    http3=Http3Spec(initial_max_data=16777216, qpack_max_table_capacity=16383),
)

with Session(impersonate=profile) as s:
    r1 = s.get("https://tls.peet.ws/api/all")
    # 单次请求临时切换预设
    r2 = s.get("https://tls.peet.ws/api/all", impersonate="safari_18_4_ios")
```

### 3. 按请求类型发送 Safari 请求头、精确顺序与删除默认头

- `header_mode` 选择请求类型：`navigate`（页面导航 / 表单 POST，默认）、`iframe`、`cors`（fetch / XHR）、`script`、`module`、`style`、`image`、`font`、`beacon`。`sec-fetch-*`、`accept`、`priority` 的取值与线上顺序均来自真实 WebKit 抓包。
- 传了 `Referer` 时自动推断 `sec-fetch-site`；带请求体的请求自动带 `Origin` 与 `Content-Length`（显式传入或传 `None` 时以你的为准）。
- `header_order=[...]` 精确指定线上顺序：列出的头按此顺序排在最前，其余按 Safari 顺序。
- 响应带 `connection_id` / `stream_id`（同一编号 = 同一条连接）与 `encoded_body_size` / `decoded_body_size`（线上字节数 / 解压后字节数）。
- 覆盖标准浏览器头（如 `Accept-Language`）会**大小写不敏感原位替换**，不破坏 Safari 请求头顺序。
- 自定义业务头按 Safari 的规则排序（WebKit 请求头字典的遍历顺序：按头名落在标准头之间，始终在 `accept-language` / `priority` / `accept-encoding` / `cookie` 之前），与真机抓包一致。
- HTTP/1.1 与 HTTP/2 顺序相同（另加首位 `Host`、末位 `Connection: keep-alive`），标准头首字母大写。
- 刷新（`Cache-Control: max-age=0`）、条件请求（`If-None-Match` / `If-Modified-Since`）按 Safari 的写法传入即可，顺序自动对齐；带 `Range` 自动发 `Accept-Encoding: identity`；跨域字体用 `header_mode="font"`（`no-cors`、不带 `Origin`）。
- 传入 `None` 可删除某条 Safari 默认头；设置 `default_headers=False` 可完全关闭默认头注入。

```python
import liutls

with liutls.Session(impersonate="safari_26_macos") as s:
    r = s.get(
        "https://httpbin.org/headers",
        headers={
            "Accept-Language": "zh-CN,zh-Hans;q=0.9",  # 原位替换
            "X-Api-Key": "secret",                     # 按 Safari 的规则排序
            "Sec-Fetch-Site": None,                    # 移除该默认头
        },
    )
    page = "https://example.com/challenge"
    s.get("https://example.com/app.js", header_mode="script", headers={"Referer": page})
    r = s.post("https://example.com/api", json={"a": 1}, header_mode="cors", headers={"Referer": page})
    print(r.connection_id, r.encoded_body_size, r.decoded_body_size)
```

### 4. `Session`（同步）与 `AsyncSession`（异步）

`Session` 与 `AsyncSession` 拥有完全一致的参数名与属性（内置连接池、TLS 1.3 PSK Session Ticket 复用与 CookieJar 持久化），支持 `with` / `async with` 上下文管理：

```python
import asyncio
import liutls

async def fetch_many():
    async with liutls.AsyncSession(impersonate="safari_26_macos", timeout=(5.0, 15.0)) as s:
        urls = [f"https://httpbin.org/get?i={i}" for i in range(20)]
        resps = await asyncio.gather(*(s.get(u) for u in urls))
        return [r.status_code for r in resps]

asyncio.run(fetch_many())
```

### 5. 常用工程配置

#### HTTP 协议版本（`http_version`）
- `"auto"`（默认）：HTTPS 优先 HTTP/2，命中 `Alt-Svc` / DNS HTTPS 记录时自动尝试升级 HTTP/3，UDP 不通无缝回退 HTTP/2。
- `"h1"` / `"h2"` / `"h3"` / `"h3_only"`：强制锁定协议版本（`"h3_only"` 严格仅走 HTTP/3，不可达时抛出 `QuicProtocolError`）。

#### 代理与零 IP 泄漏保护（`proxies` / `proxy` / `trust_env`）
- 支持 `http://`、`https://`、`socks5://`、`socks5h://`（远程 DNS 解析），支持 `user:pass@` 鉴权与 `no_proxy` 规则；`trust_env=False` 可忽略系统环境变量代理。
- **零 IP 泄漏保护**：在普通 `http://` / `https://` 代理下，`auto` / `h3` 强制走代理 TCP 隧道且**严禁发出直连 UDP 包**；若强行指定 `http_version="h3_only"` 将立即抛出 `ProxyError`。

```python
import liutls

with liutls.Session(
    proxies={
        "http": "http://user:pass@127.0.0.1:8080",
        "https": "http://user:pass@127.0.0.1:8080",
        "no_proxy": "localhost,127.0.0.1",
    },
    trust_env=False,
) as s:
    r = s.get("https://httpbin.org/ip")

# 或使用简写 + SOCKS5 远程 DNS 解析（支持代理转发 HTTP/3）
with liutls.Session(proxy="socks5h://user:pass@127.0.0.1:1080") as s:
    r = s.get("https://httpbin.org/ip")
```

#### 证书校验、mTLS 客户端证书、重定向、超时与流式下载

```python
import liutls

# 证书校验：True（内置根证书） / False（跳过校验） / "/path/to/ca.pem"（自定义 CA）
r1 = liutls.get("https://httpbin.org/get", verify=True)
r2 = liutls.get("https://localhost:8443/test", verify=False)
r3 = liutls.get("https://internal.corp/api", verify="/path/to/ca.pem")

# mTLS 双向认证客户端证书（支持单文件合并 PEM 或 (cert, key) 二元组，支持 HTTP/1.1、H2、H3 与 wss://）
with liutls.Session(cert="/path/to/client_combined.pem", verify="/path/to/ca.pem") as s:
    r_mtls = s.get("https://mtls.internal.corp/api")
    r_mtls_alt = s.get(
        "https://mtls.internal.corp/admin",
        cert=("/path/to/admin.crt", "/path/to/admin.key"),
    )

# 重定向控制（跨域自动剥离 Authorization 与原域 Cookie）
r4 = liutls.get("https://httpbin.org/redirect/2", allow_redirects=True, max_redirects=5)
r5 = liutls.get("https://httpbin.org/redirect/1", allow_redirects=False)

# 超时（单值或 (connect, read) 元组）+ 背压流式下载
with liutls.Session(timeout=(5.0, 30.0)) as s:
    with s.get("https://httpbin.org/stream-bytes/262144", stream=True) as r:
        r.raise_for_status()
        for chunk in r.iter_content(chunk_size=65536):
            process(chunk)  # noqa
```

#### `Session` 适配器与底层发送接口（`mount` / `prepare_request` / `send`）

支持 `Session.adapters`、`mount()`、`get_adapter()`、`prepare_request()`、`merge_environment_settings()`、`send()` 以及 `HTTPAdapter` / `BaseAdapter`：

```python
import liutls
from liutls import Request, HTTPAdapter

with liutls.Session(impersonate="safari_26_macos") as s:
    s.mount("https://", HTTPAdapter(max_retries=2))

    req = Request("GET", "https://httpbin.org/get", params={"k": "v"})
    prepped = s.prepare_request(req)
    env_cfg = s.merge_environment_settings(prepped.url, {}, False, True, None)
    resp = s.send(prepped, timeout=(5.0, 15.0), **env_cfg)
```

#### Safari TLS WebSocket（`ws://` 与 `wss://`）

支持同步 `WebSocket`（`liutls.ws_connect` / `Session.ws_connect`）与异步 `AsyncWebSocket`（`AsyncSession.ws_connect`，同时支持 `async with` 与 `await`），`wss://` 完整复用 Safari TLS 指纹、代理、Cookie 与 mTLS 客户端证书；握手请求的头部顺序、大小写与取值按真机 Safari 逐字节复现，并与 Safari 一样支持 `permessage-deflate` 压缩：

```python
import asyncio
import liutls

# 同步 WebSocket
with liutls.Session(impersonate="safari_26_macos") as s:
    with s.ws_connect("wss://echo.websocket.events") as ws:
        ws.send_str("hello liutls")
        print(ws.recv(timeout=5.0), ws.tls_info)

# 异步 AsyncWebSocket
async def ws_demo():
    async with liutls.AsyncSession(impersonate="safari_26_macos") as s:
        async with s.ws_connect("wss://echo.websocket.events") as ws:
            await ws.send_json({"client": "liutls"})
            print(await ws.recv(timeout=5.0))

asyncio.run(ws_demo())
```

#### 异常处理（兼容 `requests.exceptions`）

所有异常均继承自 `liutls.exceptions.RequestException`（即 `IOError`）：

- `HTTPError`（`resp.raise_for_status()`）
- `ConnectionError` $\rightarrow$ `ProxyError`、`SSLError`、`QuicProtocolError`、`WebSocketError`、`ConnectTimeout`
- `Timeout` $\rightarrow$ `ConnectTimeout`、`ReadTimeout`
- `TooManyRedirects`、`ContentDecodingError`、`JSONDecodeError`、`InvalidURL`、`InvalidHeader`、`StreamConsumedError`

#### 多进程与资源管理建议

- 推荐始终通过 `with liutls.Session() as s:` / `async with liutls.AsyncSession() as s:` 及 `with s.get(..., stream=True) as r:` 显式释放连接资源。
- 原生兼容 Linux / macOS `os.fork()`（`multiprocessing`、`Gunicorn`、`Celery`）；建议每个子进程在 `fork()` 后创建独立的 `Session` / `AsyncSession` 实例。

### 6. Linux 部署：TCP/IP 指纹与 Safari 一致

TLS、HTTP/2、HTTP/3 由 `liutls` 自己生成，各平台一致；QUIC 的 UDP 包也和 Safari 一样置 DF、IP ID 为 0。
TCP 层（SYN 选项顺序、IP ID、握手后的 ACK 窗口）由内核生成：macOS 上天然一致，Linux 上请使用
[`tools/linux-tcp-safari`](tools/linux-tcp-safari/) 中预编译的 eBPF 程序，安装后以 `LIUTLS_TCP_MARK=1` 运行即可：

```bash
cd tools/linux-tcp-safari && sudo sh install.sh
LIUTLS_TCP_MARK=1 python app.py
```

---

## 四、Rust 直接调用

除 Python 外，`liutls` 同时提供轻量级 **Rust SDK（`liutls`）**，基于预编译原生动态库运行，**无需本地编译 C/C++ 依赖**（~1.5s 编译完成），支持 macOS arm64、Linux x86_64/aarch64 与 Windows x86_64：

```toml
# 方式 1：从 crates.io 安装（构建时自动下载对应平台二进制并严格校验 SHA-256）
[dependencies]
liutls = "0.1"

# 方式 2：从 GitHub 仓库直接依赖（已内置全平台动态库，支持离线构建）
# liutls = { git = "https://github.com/cherished-liuxu/liutls.git" }
```

```rust
use std::time::Duration;
use liutls::Session;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let session = Session::builder()
        .impersonate("safari_18_4_macos")
        .http_version("auto")
        .build()?;

    let resp = session
        .get("https://tls.peet.ws/api/all")
        .header("Accept-Language", "zh-CN,zh;q=0.9")
        .timeout(Duration::from_secs(10))
        .send()?
        .raise_for_status()?;
    println!("status={} proto={} tls={:?}", resp.status_code, resp.http_version, resp.tls_info);

    // Safari TLS WebSocket
    let mut ws = session.ws_connect("wss://echo.websocket.events")?;
    ws.send_text("hello from rust")?;
    println!("{:?}", ws.recv_timeout(Duration::from_secs(5))?);
    ws.close(1000, "bye")?;
    Ok(())
}
```

**异步**：`send_async()` 返回标准 `Future`，tokio / async-std / smol 均可直接 `.await`，等待时不占线程，同一 `Session` 的并发请求共享连接，丢弃 future 即取消请求：

```rust
let session = liutls::Session::builder().impersonate("safari_26_macos").build()?;
let resp = session.get("https://example.com/").header_mode("navigate").send_async().await?;
let handles: Vec<_> = urls.iter()
    .map(|u| tokio::spawn(session.get(u.clone()).header_mode("cors").send_async()))
    .collect();
```

> 生产部署如需移动动态库路径，可通过环境变量 `LIUTLS_LIB_PATH=/path/to/libliutls.{dylib,so,dll}` 覆盖加载路径。

---

## 五、问题反馈与交流

问题反馈可以联系 **cherished-89**，或者扫码进群：

<img src="https://raw.githubusercontent.com/cherished-liuxu/liutls/main/assets/feedback_group_qr.png" alt="liutls 问题反馈群二维码" width="260" />
