# orivon branch

This branch is the Swarm light node (`antd`) built as a WebAssembly component for `wasm32-wasip2`,
based on the upstream tag `v0.5.64`. Every change is a commit on top of that tag; upstream history and
files are untouched. Licensed under Apache-2.0 (`LICENSE-APACHE`, `LICENSE-MIT` unchanged).

It runs single-threaded: the runtime is `current_thread`, blocking work runs inline, and the instance
lock, interface enumeration, UPnP, signals and the chain HTTP client that WASI has no equivalent for
are replaced by no-ops or removed. Checked under wasmtime 49 with the `swap-enable: false`,
`storage-incentives-enable: false` config: the HTTP API answers, the peer set passes 50 within
seconds, `/chunks/<ref>` returns verifying chunks, a missing chunk answers 404.

## Build

```sh
export RUSTUP_HOME=...      # rustup install, stable toolchain with the wasm32-wasip2 target
export CARGO_HOME=...
export WASI_SDK_PATH=...    # wasi-sdk 34 or later
export ORIVON_JCO_DIR=...   # npm prefix with @bytecodealliance/jco-transpile@0.15.0
orivon/build.sh             # dist/antd.wasm, dist/antd.p2/, dist/LICENSE
```

`CARGO_TARGET_DIR`, `OUT_DIR` and `CARGO_JOBS` (default 2) are optional. Built with rustc 1.98.1; the
workspace asks for 1.99, so the script passes `--ignore-rust-version`. jco is not a dependency of this
repository: `orivon/transpile.mjs` drives the library installed under `ORIVON_JCO_DIR`, with the async
import list the Orivon WASI host expects.

Run it outside Orivon:

```sh
wasmtime run -S inherit-network=y -S allow-ip-name-lookup=y -S tcp=y -S udp=y \
  --dir <data-dir>::/data dist/antd.wasm --config=/data/ant.yaml --no-control-socket --no-disk-cache
```

## Commits on top of v0.5.64

1. `fs2` and `rusty-leveldb` vendored: `fs2` gets WASI no-op locks, `rusty-leveldb` moves to `errno` 0.3.
2. `rusty-leveldb`: `RandomAccess` reads with seek plus read on WASI.
3. `Cargo.lock` follows the vendored `fs2` and `rusty-leveldb`.
4. `ant-p2p`: no `if-addrs` on WASI; same-LAN dialing falls back to its "enumeration failed" path.
5. `ant-chain`: no `reqwest` on WASI; `ChainClient` answers only through a host transport.
6. `ant-p2p`: the swarm is assembled without `SwarmBuilder`; no UPnP; no `tokio::signal`; the stewardship file-size cap fits 32-bit `usize`.
7. `ant-p2p`: `libp2p-tcp` and `libp2p-dns` as direct dependencies on WASI; the dnsaddr resolver skips the system config.
8. `if-watch` vendored: a WASI arm that never observes an interface.
9. `libp2p-dns` vendored: `Transport::system()` is gated out on WASI.
10. `fs4` vendored: a WASI `FileExt` with no-op locks for `antd`'s instance lock; `antd` shutdown has a WASI arm.
11. `tokio` 1.52.1 vendored: the blocking pool runs inline on WASI; `antd` uses the `current_thread` flavor there.
12. `std::process::id()` panics on WASI: `antd` and `ant-gateway` (and the transfer-scan temp name in `ant-chain`) stop calling it.
13. `futures-timer` vendored: `Delay` is built on `tokio::time::sleep` instead of a helper OS thread.
14. `Cargo.lock` follows the direct dependencies and the `futures-timer` and `tokio` patches.
15. `fs4` vendored: `available_space` answers `Unsupported` on WASI (the disk cache calls it).
16. `orivon/`: this file, `build.sh` and `transpile.mjs`.

## Known limits

- Chain features (postage purchase, chequebook deploy) need a host chain transport; `antd` installs none,
  so they fail as if no RPC URL were configured.
- Some code paths with their own OS threads exist (the persistent chunk cache, SWAP, PSS); they were not
  exercised. Run with `--no-disk-cache`.
