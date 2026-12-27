# Sodium Rust

Sodium Rust is a Rust implementation of portable voxel-optimization primitives plus a native
Peak/Horizon client mod for conservative entity culling.

**Current status:** the portable core is tested and a native `.hmod` source package can be built for
the pinned Horizon release. The native launcher compilation and on-device test have not been
performed in this environment.

## What is implemented

### Portable core

`src/core` is a dependency-free Rust crate containing algorithms and data structures for:

- greedy section meshing, face masks, and mesh serialization;
- Morton ordering, octrees, Hi-Z, AABBs, frusta, and line-of-sight helpers;
- batching, instancing, vertex packing, mipmaps, and texture atlases;
- lighting, shadows, LOD, lookup tables, and streaming update queues;
- local/native job queues, redraw throttling, and deterministic random-tick predicates;
- bounded pools, SoA storage, border welding, and world-generation helpers.

These are reusable algorithms, not automatically installed engine replacements. In particular,
the crate does not replace Peak's chunk meshes or issue GPU commands by itself.

Run the core tests with Cargo on `PATH`:

```sh
./tools/test-core.sh
# or
cargo test --manifest-path src/core/Cargo.toml
```

The suite currently contains **49 passing tests**. The core crate is intentionally excluded from
the mod workspace so these tests do not need to download the Horizon SDK.

### Native Horizon mod

The root crate uses Horizon mod API `0.2` and the `render_living_pre` hook. It registers three
client settings:

| Setting | Default | Behavior in the draft |
| --- | --- | --- |
| `entity_frustum` | on | Reject only when all projected bounding-box corners are outside the same view plane. |
| `entity_occlusion` | on | Reject only when the center/eye rays and every bounding-box corner are blocked. Missing data or a clear ray keeps the entity drawn. |
| `entity_distance` | off | Optional render-only distance limit of 128 blocks; gameplay and ticking are unchanged. |

The hook uses public `ClientHost` reads and `level_clip`; it does not use server-only line-of-sight
calls. Cancellation is render-only.

## Download the alpha artifact

The **Build sodium rust alpha** workflow in GitHub Actions builds and validates the native source
package with the pinned `cargo-horizon-mod` tool, then uploads it as the `sodium-rust-alpha`
artifact. To download it:

1. Open the repository's [Actions tab](https://github.com/kushaladhikari982648-lgtm/Sodium-rust-/actions).
2. Open a successful **Build sodium rust alpha** run.
3. Download **sodium-rust-alpha** from the run's **Artifacts** section and extract the ZIP.
   The downloadable file is `sodium_rust.hmod`.

The workflow runs automatically on pushes to this branch. The manual **Run workflow** button appears
only after the workflow file is merged into the default branch.
Artifacts are retained for 30 days after the run. This is still a native source package: the
Peak launcher must compile it, and on-device compatibility has not been tested.

## Feature and platform boundary

| Feature | Status |
| --- | --- |
| Portable meshing/culling/math utilities | Implemented and unit-tested in `src/core`. |
| Entity frustum and occlusion culling hook | Native source implemented; launcher compilation and device validation are still required. |
| Optional entity distance culling | Native source implemented; disabled by default. |
| Greedy meshing in Peak's renderer | Not wired into the game; no chunk-mesh replacement API was established. |
| GPU instancing/compute/depth prepass | Backend-neutral traits and helpers only; not a Peak renderer integration. |
| Random tick throttling in game simulation | Portable predicate only; the hook is server-side and is not used by this client mod. |
| 32-bit Peak APK | Not supported for code mods. Use a 64-bit Peak/Horizon runtime. |

Horizon code mods and the Peak code-mod route are **64-bit-only**. Content-only API mods have a
different support matrix and are not what this repository builds.

## Build the native `.hmod`

The project is pinned to Peak's `horizon/ENGINE` revision:

```text
c666da0ce8ba97d5542e9d321d40f9df10455e29
```

The manifest's `[native]` section also pins the matching mixin tool revision. Install the matching
`cargo-horizon-mod` tool and run from the repository root:

```sh
cargo horizon-mod build
```

On a fresh checkout, the tool fetches the signed SDK into the ignored `.horizon/sdk/` directory.
The build writes the native source package to `target/horizon-mod/sodium_rust.hmod`. The root mod
uses the core sources as a Rust module, so it has no registry dependency of its own; the standalone
`src/core` crate remains independently testable.

Validate the archive with the matching tool:

```sh
cargo horizon-mod check target/horizon-mod/sodium_rust.hmod
```

Native packages contain Rust source and are compiled by the Peak launcher against the pinned
build. To install it, copy the `.hmod` into Peak's mods folder (or add it from the Mods screen) and choose
Build. On a 64-bit Android phone, Peak compiles the source itself, with its bundled Rust toolchain.
Native-code trust must be enabled for compiling native packages. Test
it on a compatible **64-bit** Peak/Horizon installation. A native package is not a precompiled
Android library, and the package alone does not prove device compatibility.

For a Peak phone, use Peak's documented `tools/mods/compile_mods.py` conversion to produce the
WebAssembly `.hmod` from this native source package. The conversion is required because a phone
does not compile native Rust; mods using only hook APIs can be converted this way.

## Repository layout

- `Cargo.toml` — root mod package and pinned SDK metadata.
- `horizon-mod.toml` — shared Horizon manifest (`sodium_rust`, API `0.2`, client).
- `src/lib.rs` — hook registration, settings, and the nested core source module.
- `src/entity_culling.rs` — conservative culling decisions and tests.
- `src/core/` — standalone, dependency-free portable algorithms crate, also included as mod source.
- `assets/sodium_rust/lang/en_us.json` — setting labels and tooltips.
- `tools/` — core test and optional build helpers.

`.horizon/`, Cargo build output, `mod.wasm`, and `.hmod` files are ignored. The `.horizon/sdk/api`
symlink used during local source inspection is environment-local and is not a substitute for the
SDK fetch performed by `cargo horizon-mod`.

## Verification notes

- `cargo test --manifest-path src/core/Cargo.toml`: **49 passed, 0 failed** with the temporary
  Rust/Cargo 1.99.0 toolchain.
- The core sources also pass a direct Rust source-module compilation probe.
- The native package's ZIP paths, manifest pins, source entries, and resources are checked during
  packaging. This is not a substitute for the official `cargo horizon-mod check` or launcher build.
- Hook and host declarations were inspected in the pinned Horizon source. Full native compilation
  and runtime behavior still need validation with the real SDK and a compatible device.
