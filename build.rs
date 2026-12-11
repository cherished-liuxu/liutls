use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

// SHA256_TABLE_START
const SHA256_TABLE: &[(&str, &str)] = &[
    ("aarch64-apple-darwin", "bf9aaf434ebfb81ce7873d19dca9cf31906393e498fc6b5ff008dc7fa81747d5"),
    ("x86_64-unknown-linux-gnu", "0368c645adb6654869ddeb0880b28433feb742a74388e7781d3970e6b39575a5"),
    ("aarch64-unknown-linux-gnu", "756314982b59edcc629f5ee55038ba850b8a6a9d53c7c21c7a1fadcdabab0d9e"),
    ("x86_64-pc-windows-msvc", "3178fa486ec9f0ffb6e6cec37e12ff3d6507997cf3ae5621bfd62eb3cd7d4907"),
];
// SHA256_TABLE_END

fn target_platform(target: &str) -> Option<(&'static str, &'static str)> {
    match target {
        "aarch64-apple-darwin" => Some(("aarch64-apple-darwin", "libliutls.dylib")),
        "x86_64-unknown-linux-gnu" | "x86_64-unknown-linux-musl" => {
            Some(("x86_64-unknown-linux-gnu", "libliutls.so"))
        }
        "aarch64-unknown-linux-gnu" | "aarch64-unknown-linux-musl" => {
            Some(("aarch64-unknown-linux-gnu", "libliutls.so"))
        }
        "x86_64-pc-windows-msvc" | "x86_64-pc-windows-gnu" => {
            Some(("x86_64-pc-windows-msvc", "liutls.dll"))
        }
        _ => None,
    }
}

fn expected_sha256(platform_dir: &str) -> Option<&'static str> {
    SHA256_TABLE
        .iter()
        .find(|(k, _)| *k == platform_dir)
        .map(|(_, v)| *v)
        .filter(|v| !v.is_empty())
}

fn main() {
    println!("cargo:rerun-if-env-changed=LIUTLS_LIB_PATH");
    println!("cargo:rerun-if-env-changed=LIUTLS_DOWNLOAD_URL");
    println!("cargo:rerun-if-changed=build.rs");

    // Allow docs.rs offline builds without fetching native binaries.
    if env::var_os("DOCS_RS").is_some() {
        println!("cargo:rustc-env=LIUTLS_BUNDLED_LIB_PATH=");
        return;
    }

    // 1. Explicit user override via LIUTLS_LIB_PATH.
    if let Ok(explicit) = env::var("LIUTLS_LIB_PATH") {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() {
            let p = PathBuf::from(trimmed);
            let abs = fs::canonicalize(&p).unwrap_or(p);
            println!("cargo:rustc-env=LIUTLS_BUNDLED_LIB_PATH={}", abs.display());
            return;
        }
    }

    let target = env::var("TARGET").unwrap_or_default();
    let Some((platform_dir, lib_file)) = target_platform(&target) else {
        println!(
            "cargo:warning=liutls: no precompiled binary registered for target '{target}'; set LIUTLS_LIB_PATH at build or runtime"
        );
        println!("cargo:rustc-env=LIUTLS_BUNDLED_LIB_PATH=");
        return;
    };

    // 2. Local bundled libs/<platform>/<lib_file> (present automatically for git deps).
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let bundled = manifest_dir.join("libs").join(platform_dir).join(lib_file);
    if bundled.is_file() {
        let abs = fs::canonicalize(&bundled).unwrap_or(bundled);
        verify_sha256_if_configured(&abs, platform_dir);
        println!("cargo:rustc-env=LIUTLS_BUNDLED_LIB_PATH={}", abs.display());
        return;
    }

    // 3. Download into OUT_DIR (crates.io install path).
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let dest = out_dir.join(lib_file);
    if dest.is_file() {
        if let Some(expected) = expected_sha256(platform_dir) {
            if sha256_file(&dest).ok().as_deref() == Some(expected) {
                println!("cargo:rustc-env=LIUTLS_BUNDLED_LIB_PATH={}", dest.display());
                return;
            }
            let _ = fs::remove_file(&dest);
        } else {
            println!("cargo:rustc-env=LIUTLS_BUNDLED_LIB_PATH={}", dest.display());
            return;
        }
    }

    let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".to_string());
    let mut urls = Vec::new();
    if let Ok(custom) = env::var("LIUTLS_DOWNLOAD_URL") {
        if !custom.trim().is_empty() {
            urls.push(custom.trim().to_string());
        }
    } else {
        urls.push(format!(
            "https://raw.githubusercontent.com/cherished-liuxu/liutls/v{version}/libs/{platform_dir}/{lib_file}"
        ));
        urls.push(format!(
            "https://raw.githubusercontent.com/cherished-liuxu/liutls/main/libs/{platform_dir}/{lib_file}"
        ));
    }

    let tmp = out_dir.join(format!("{lib_file}.download"));
    let mut downloaded = false;
    let mut last_err = String::new();
    for url in &urls {
        let _ = fs::remove_file(&tmp);
        match download_file(url, &tmp) {
            Ok(()) => {
                downloaded = true;
                break;
            }
            Err(e) => {
                last_err = format!("{url}: {e}");
            }
        }
    }

    if !downloaded {
        let _ = fs::remove_file(&tmp);
        panic!(
            "liutls: failed to locate or download precompiled '{lib_file}' for '{target}'. \
             Set LIUTLS_LIB_PATH=/path/to/{lib_file} for offline builds. Last error: {last_err}"
        );
    }

    verify_sha256_if_configured(&tmp, platform_dir);
    fs::rename(&tmp, &dest).unwrap_or_else(|e| {
        let _ = fs::remove_file(&tmp);
        panic!("liutls: failed to move downloaded binary to {}: {e}", dest.display());
    });
    println!("cargo:rustc-env=LIUTLS_BUNDLED_LIB_PATH={}", dest.display());
}

fn verify_sha256_if_configured(path: &Path, platform_dir: &str) {
    if let Some(expected) = expected_sha256(platform_dir) {
        let actual = sha256_file(path).unwrap_or_else(|e| {
            panic!("liutls: failed to hash {}: {e}", path.display());
        });
        if !actual.eq_ignore_ascii_case(expected) {
            let _ = fs::remove_file(path);
            panic!(
                "liutls: SHA-256 mismatch for {}! expected={expected}, actual={actual}",
                path.display()
            );
        }
    }
}

fn download_file(url: &str, dest: &Path) -> Result<(), String> {
    let dest_str = dest.to_string_lossy().to_string();

    // Try curl first (macOS, Linux, and built-in curl.exe on Windows 10/11).
    let curl_bin = if cfg!(windows) { "curl.exe" } else { "curl" };
    if let Ok(status) = Command::new(curl_bin)
        .args([
            "-fsSL",
            "--retry",
            "3",
            "--connect-timeout",
            "15",
            "-o",
            &dest_str,
            url,
        ])
        .status()
    {
        if status.success() && dest.is_file() {
            return Ok(());
        }
    }

    #[cfg(windows)]
    {
        let script = format!(
            "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             Invoke-WebRequest -UseBasicParsing -Uri '{}' -OutFile '{}'",
            url.replace('\'', "''"),
            dest_str.replace('\'', "''")
        );
        let status = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .status()
            .map_err(|e| format!("failed to spawn powershell: {e}"))?;
        if status.success() && dest.is_file() {
            return Ok(());
        }
        return Err(format!("powershell Invoke-WebRequest exited with {status}"));
    }

    #[cfg(not(windows))]
    Err("curl download failed".to_string())
}

// Pure-Rust FIPS 180-4 SHA-256 (zero external build-dependencies).
fn sha256_file(path: &Path) -> std::io::Result<String> {
    let data = fs::read(path)?;
    Ok(sha256_hex(&data))
}

fn sha256_hex(msg: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (msg.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(msg.len() + 72);
    padded.extend_from_slice(msg);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = String::with_capacity(64);
    for word in h {
        out.push_str(&format!("{word:08x}"));
    }
    out
}
