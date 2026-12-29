# 32-bit Android (`armeabi-v7a`) for Silk Launcher

This document covers the 32-bit ARM port of **Silk Launcher v1.8.1** (`sl.as.silklauncher`, upstream
`decreased890-del/Silk-Launcher` @ `38c49af`): why the shipped APK does not install on a 32-bit phone, what was changed,
how to build and verify the result, and what a 32-bit build cannot do.

---

## 1. The problem, measured

The v1.8.1 debug APK (`SilkLauncher-Android-1.8.1-38c49af-debug.apk`, 41,301,833 bytes) contains exactly two native
library folders:

```
lib/arm64-v8a/libc++_shared.so        1,292,904
lib/arm64-v8a/libfalcon_android.so   16,341,544
lib/x86_64/libc++_shared.so           1,252,080
lib/x86_64/libfalcon_android.so      18,071,872
```

`tools/apk_abis.py` says the same thing in one line:

```
  ABI          BITS  CODE      LIBRARIES
  arm64-v8a    64    aarch64   libc++_shared.so, libfalcon_android.so
  x86_64       64    x86-64    libc++_shared.so, libfalcon_android.so
  installs on: 64-bit devices only - 32-bit phones cannot install this APK
```

On a 32-bit device Android refuses the install before any of the app runs:

```
adb install SilkLauncher-Android-1.8.1-38c49af-debug.apk
Failure [INSTALL_FAILED_NO_MATCHING_ABIS: Failed to extract native libraries, res=-113]
```

Two different devices hit this:

- **32-bit-only phones and tablets** (an ARMv7 SoC, or a 64-bit-capable SoC shipped with a 32-bit kernel/user space -
  common on cheap devices). `Build.SUPPORTED_ABIS` is `armeabi-v7a` and nothing else.
- **A 64-bit phone deliberately running 32-bit user space** (some vendor builds, a few TV boxes and tablets). It reports
  32-bit ABIs only, so `arm64-v8a` does not help it either.

### Why the APK cannot simply be repacked

`libfalcon_android.so` is 16 MB of compiled ARM64 machine code - the C++20 engine, the launcher core, the axios/JNI
bridge. It is not bytecode and it is not portable: a 32-bit process cannot map or execute it. There is no repack, no
flag, no manifest change that makes an `arm64-v8a` library run on an ARMv7 CPU. The only fix is to **compile the same
sources with an ARMv7 target**, which is what the Android ABI `armeabi-v7a` is, and that is what this port does.

---

## 2. What was changed (`patches/0001-android-32bit-armeabi-v7a.patch`)

| File | Change | Why |
| --- | --- | --- |
| `android/app/build.gradle.kts` | `armeabi-v7a` joins the default ABI set; `-PfalconAbis=armeabi-v7a` builds a 32-bit-only APK | one universal APK that installs on both kinds of device, plus a 32-bit-only build for sideloading on a 32-bit phone |
| `CMakeLists.txt` | `FALCON_VULKAN` forced `OFF` for 32-bit Android | `src/vulkan/vk_core.cpp` is written for 64-bit handles (the project already switches Vulkan off for 32-bit Windows for this reason), and Gradle passes `-DFALCON_VULKAN=ON` for *every* ABI. Without this the 32-bit build either fails to link or produces a renderer that cannot be used on a 32-bit device. |
| `CMakeLists.txt` | `M3_HAS_TAIL_CALL=0` for `armeabi-v7a` | wasm3 marks every interpreter opcode dispatch `__attribute__((musttail))`; LLVM's 32-bit ARM backend cannot satisfy that and clang dies in instruction selection on `m3_compile.c` (`failed to perform tail call elimination on a call site marked musttail`) - the ABI does not build at all without this. wasm3 then emits an ordinary call and return (same result, one frame deeper). Found by the first CI run of this patch. |
| `CMakeLists.txt` | `-mfpu=neon` for `armeabi-v7a`, `FALCON_ANDROID_NEON=OFF` to opt out | the NDK's v7a default is VFPv3-D16 **without** NEON, which leaves terrain generation and the vertex paths scalar. Every device that can run the app (`minSdk 26`) has NEON. The softfp float ABI is unchanged, so `libc++_shared.so` for v7a is still the right one. |
| `LauncherActivity.kt` | a 32-bit process asks for OpenGL ES instead of Vulkan | the saved Graphics API setting may say Vulkan; the 32-bit `.so` has no Vulkan in it, so the request would only produce a fallback (and a log line) at best |
| `.github/workflows/android.yml` | ABI set is a `workflow_dispatch` input (default `arm64-v8a,armeabi-v7a,x86_64`), passed to Gradle; the APK check reads ELF class + `e_machine` of every `lib/<abi>/*.so`; artifact/file names carry the ABI set | the old check hard-coded `arm64-v8a` + `x86_64`, so a 32-bit build would have failed CI, and a `lib/armeabi-v7a/` holding 64-bit code would have passed it |
| `tools/apk_abis.py` (new) | standalone APK ABI checker (Python 3 stdlib only) | "will this install on my phone?" answered from the APK itself, on any machine |
| `android/README.md`, `README.md` | the 32-bit build, its limits and how to verify | - |

Everything else is untouched: the engine sources are already pointer-size clean (the project builds 32-bit x86 for
Windows 2000/XP), and no NEON intrinsics or AArch64-specific code exist to port.

---

## 2b. Result: the 32-bit APK builds and verifies

The port was built by CI against upstream `38c49af` (run
[52593321931](https://github.com/kushaladhikari982648-lgtm/Sodium-rust-/actions/runs/52593321931), both jobs green):

| | |
| --- | --- |
| File | `SilkLauncher-Android-1.8.1-armeabi-v7a-debug.apk` |
| Size | 16,578,323 bytes (the arm64 APK alone carries 16.3 MB of arm64 code; this one is the whole app) |
| SHA-256 | `7a3195ea930d4cd8baae526cc94d41abc75b0f3b0b461c13c8da0616a9ce2bd2` |
| Package | `sl.as.silklauncher`, versionName `1.8.1`, versionCode `10801`, minSdk 26, targetSdk 35 |
| Libraries | `lib/armeabi-v7a/libfalcon_android.so` (11,414,884 B), `lib/armeabi-v7a/libc++_shared.so` |
| Signature | APK Signing Block present (v2/v3, AGP debug key; no v1 JAR signature, which is normal for AGP 8 and fine at minSdk 26) |

`tools/apk_abis.py` on the built file:

```
  ABI          BITS  CODE      LIBRARIES
  armeabi-v7a  32    arm       libc++_shared.so, libfalcon_android.so
  installs on: 32-bit devices only - 64-bit-only devices may refuse it
apk_abis: OK - armeabi-v7a
```

`readelf -h` on `libfalcon_android.so` from the APK:

```
Class: ELF32          Machine: ARM
Type:  DYN (Shared object file)
Flags: 0x5000200, Version5 EABI, soft-float ABI
```

and its `DT_NEEDED` list is the 32-bit Android set the sources ask for: `libandroid.so`, `liblog.so`, `libEGL.so`,
`libGLESv3.so`, `libOpenSLES.so`, `libdl.so`, `libm.so`, `libc++_shared.so`, `libc.so` - **no `libvulkan.so`**, which is
the `FALCON_VULKAN=OFF` decision above showing up in the artefact. `JNI_OnLoad` and 19 `Java_com_falcon_*` entry points
are exported, so the Java side can reach the library.

The same run also produced the universal APK (`arm64-v8a,armeabi-v7a,x86_64`), which installs on both kinds of device.
The workflow's final form (each ABI built one at a time, `--max-workers=2`, after the three-ABI job ran the 4-core runner
out of memory once) is run [52599191879](https://github.com/kushaladhikari982648-lgtm/Sodium-rust-/actions/runs/52599191879),
also green for both jobs.

### Two build blockers found on the way (both in the patch)

1. `git -C silk apply patches/*.patch` - the patch path resolves inside `silk/`; CI needs the absolute path.
2. **wasm3 cannot be compiled for 32-bit ARM with clang as-is**: the interpreter marks every opcode dispatch
   `__attribute__((musttail))` and LLVM's ARM backend dies in instruction selection - `fatal error: error in backend:
   failed to perform tail call elimination on a call site marked musttail` on `m3_compile.c`. `M3_HAS_TAIL_CALL=0`
   (wasm3's own switch) makes it emit an ordinary call and return instead: same results, one extra frame, slightly
   slower dispatch, and wasm `return_call` opcodes are no longer claimed. Without that define `armeabi-v7a` does not
   build at all.

---

## 3. Building

### GitHub Actions (what `.github/workflows/android-32bit.yml` does)

The workflow clones the upstream tree at the pinned commit, applies the patch, and builds two APKs:

- `SilkLauncher-Android-1.8.1-armeabi-v7a-debug.apk` - 32-bit only, the one a 32-bit phone installs;
- `SilkLauncher-Android-1.8.1-arm64-v8a-armeabi-v7a-x86_64-debug.apk` - universal, installs on 32-bit and 64-bit
  devices (this is the one to give to other people, since it works everywhere).

Both are debug-signed with Gradle's standard debug keystore, so they install beside a Play/F-Droid install only after
uninstalling that copy (different signature).

### Locally

```bash
git clone https://github.com/decreased890-del/Silk-Launcher.git
cd Silk-Launcher && git checkout 38c49af
git am /path/to/0001-android-32bit-armeabi-v7a.patch     # or: git apply

cd android
gradle assembleDebug -PfalconAbis=armeabi-v7a            # 32-bit only
gradle assembleDebug                                     # universal (default)
```

Requirements are upstream's: JDK 17, Android SDK 35, NDK `27.2.12479018`, CMake `3.22.1`. The native build fetches
`nlohmann/json`, `stb`, `miniaudio` and `wasm3` at configure time, so the first build needs network access.

---

## 4. Verifying

```bash
python3 tools/apk_abis.py app-debug.apk --expect armeabi-v7a --fail-on-extra
```

The tool reads the zip and each library's ELF header, so it catches the two failures a folder listing cannot: a missing
ABI, and an ABI folder holding the wrong class of code.

On the device:

```bash
adb shell dumpsys package sl.as.silklauncher | grep -E "primaryCpuAbi|versionName"
# primaryCpuAbi=armeabi-v7a       <- the 32-bit library is what is installed
adb shell getprop ro.product.cpu.abilist    # what the device can run, e.g. armeabi-v7a,armeabi
```

If `adb install` still says `INSTALL_FAILED_NO_MATCHING_ABIS`, the APK you have is the 64-bit one - check it with
`tools/apk_abis.py`, that is exactly what the message means.

---

## 5. What a 32-bit build cannot do

- **No Vulkan renderer.** OpenGL ES 3 (the default) and the software/CPU renderer are there. On 32-bit-only hardware
  Vulkan drivers effectively do not exist, so nothing is lost - but selecting *Vulkan* in Graphics Settings on a 32-bit
  install falls back to OpenGL ES.
- **~2-3 GB of address space for the whole process**, not "as much RAM as the phone has". Textures, meshes, the world
  and the JVM-less game heap all live in it. On a 1-2 GB device: render distance 6-8, LODs moderate, no 256x/512x
  resource packs, and one heavy shader pack at a time. Symptoms of running out are an abort in the log rather than a
  dialog (allocation failure), or the launcher being killed while the game runs.
- **No 16 KB page requirement**: irrelevant on 32-bit, the 64-bit APK keeps it.
- 32-bit builds are *slower* at the same clock than arm64 (half the registers, 32-bit pointers means more register
  pressure, no AArch64 NEON with 32 registers). Expect a lower frame rate than the same phone under a 64-bit build.

---

## 6. If something fails

| Symptom | Cause / fix |
| --- | --- |
| `INSTALL_FAILED_NO_MATCHING_ABIS` | the APK has no library for this device's ABI - run `tools/apk_abis.py` on the APK you are installing |
| `INSTALL_FAILED_UPDATE_INCOMPATIBLE` / "App not installed" | a copy with a different signature (Play, F-Droid, another debug key) is installed - uninstall it first |
| `INSTALL_FAILED_INSUFFICIENT_STORAGE` | the universal APK carries every ABI (bigger than the old two-ABI one); use the `armeabi-v7a`-only APK on a 32-bit phone |
| SIGILL (`Illegal instruction`) immediately on launch | the device reports no NEON (`adb shell cat /proc/cpuinfo \| grep -i neon`): build with `-DFALCON_ANDROID_NEON=OFF` added to the CMake arguments in `android/app/build.gradle.kts` |
| killed while playing, no crash report | 32-bit address space: lower the render distance / LOD distance, drop the shader pack |
| launcher works, game process dies at `dlopen` | the APK's `lib/armeabi-v7a/` was mixed with another ABI's `.so` - rebuild instead of swapping files |
