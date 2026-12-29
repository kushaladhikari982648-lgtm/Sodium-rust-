# Silk Launcher - 32-bit Android port

A 32-bit ARM (`armeabi-v7a`) port of **Silk Launcher v1.8.1** (`sl.as.silklauncher`, upstream
[`decreased890-del/Silk-Launcher`](https://github.com/decreased890-del/Silk-Launcher) @ `38c49af`), so the launcher can be
installed on 32-bit phones and tablets - the ones the released APK cannot install on at all.

| | |
| --- | --- |
| Port, as a patch | [`patches/0001-android-32bit-armeabi-v7a.patch`](patches/0001-android-32bit-armeabi-v7a.patch) |
| APK checker (any machine, Python 3 stdlib) | `tools/apk_abis.py` (in the patch) |
| CI that builds the APKs | [`.github/workflows/android-32bit.yml`](.github/workflows/android-32bit.yml) |
| Full write-up | [`docs/ANDROID_32BIT.md`](docs/ANDROID_32BIT.md) |

## Why the released APK does not install on a 32-bit phone

The v1.8.1 APK ships native code for `arm64-v8a` and `x86_64` only:

```
lib/arm64-v8a/libfalcon_android.so   16,341,544
lib/x86_64/libfalcon_android.so      18,071,872
```

Android installs an APK only when it holds a library for one of the device's ABIs, so on a 32-bit device it fails
before the app starts:

```
Failure [INSTALL_FAILED_NO_MATCHING_ABIS: Failed to extract native libraries, res=-113]
```

`libfalcon_android.so` is compiled ARM machine code, not bytecode: the 32-bit library has to be **built** for 32-bit ARM
(`armeabi-v7a`), and that is what the patch does - the same sources and the same CMake target, through the NDK's
`armv7a-linux-androideabi` toolchain, with the three things a 32-bit Android build needs set correctly: no Vulkan
renderer (it is written for 64-bit handles), NEON on, and the WebAssembly interpreter built without `musttail` (LLVM's
32-bit ARM backend cannot emit it, and clang dies in instruction selection without that switch - see
[`docs/ANDROID_32BIT.md`](docs/ANDROID_32BIT.md)).

## The 32-bit APK (built and verified)

**[SilkLauncher-Android-1.8.1-armeabi-v7a-debug.apk](https://drive.google.com/file/d/13aERb_GtyCIOI-gsNqqPlcHq659c3jHf/view)**
- 16,578,323 bytes, SHA-256 `7a3195ea930d4cd8baae526cc94d41abc75b0f3b0b461c13c8da0616a9ce2bd2`, package
`sl.as.silklauncher` 1.8.1 (versionCode 10801, minSdk 26), one ABI: `lib/armeabi-v7a/libfalcon_android.so` (ELF32 ARM,
soft-float, `JNI_OnLoad` exported, no `libvulkan.so`) + `libc++_shared.so`. Built by CI run
[52593321931](https://github.com/kushaladhikari982648-lgtm/Sodium-rust-/actions/runs/52593321931) from upstream
`38c49af` + the patch in this repository.

Debug-signed with Gradle's standard debug key, so uninstall any existing Silk Launcher / Play copy first (a different
signature cannot be installed over it). It installs on 32-bit Android 8.0+ devices.

### Rebuilding, or getting the universal APK

Run the **Android 32-bit APK (armeabi-v7a)** workflow (Actions -> Run workflow). It builds two APKs (one job each,
one ABI at a time) and uploads them as artifacts (`gh run download <run-id>`):

- `SilkLauncher-Android-1.8.1-armeabi-v7a-debug.apk` - 32-bit only: the APK a 32-bit phone installs;
- `SilkLauncher-Android-1.8.1-arm64-v8a-armeabi-v7a-x86_64-debug.apk` - universal: installs on 32-bit **and** 64-bit
  devices, so it is the one to hand to someone whose phone you do not know.

## Build it yourself

```bash
git clone https://github.com/decreased890-del/Silk-Launcher.git
cd Silk-Launcher && git checkout 38c49af
git apply /path/to/patches/0001-android-32bit-armeabi-v7a.patch

cd android
gradle assembleDebug -PfalconAbis=armeabi-v7a     # 32-bit only
gradle assembleDebug                              # universal (now the default ABI set)
```

JDK 17, Android SDK 35, NDK `27.2.12479018`, CMake `3.22.1` - the upstream requirements.

## Check any APK's ABIs

```bash
python3 tools/apk_abis.py some.apk
#   ABI          BITS  CODE      LIBRARIES
#   arm64-v8a    64    aarch64   libc++_shared.so, libfalcon_android.so
#   installs on: 64-bit devices only - 32-bit phones cannot install this APK

python3 tools/apk_abis.py some.apk --expect armeabi-v7a   # exit 1 if the 32-bit library is missing
```

It reads the ELF class and `e_machine` of every `lib/<abi>/*.so`, so a `lib/armeabi-v7a/` that holds 64-bit code (a
mis-set `-DANDROID_ABI`, a copied build directory) is caught here instead of on the phone.

## Limits of a 32-bit build

No Vulkan renderer (OpenGL ES 3 and software only), ~2-3 GB of address space for the whole process (keep the render
distance around 6-8 and skip 512x packs on a small-RAM device), and somewhat lower frame rates than arm64 at the same
clock. Details, device-side checks and troubleshooting: [`docs/ANDROID_32BIT.md`](docs/ANDROID_32BIT.md).

## Licensing

The patch is a build-configuration change to upstream Silk Launcher, which is Apache-2.0 + PolyForm Shield with its own
fork/redistribution notice - read upstream's `LICENSE` before republishing an APK built from it. The workflow here
fetches upstream at build time and does not redistribute the sources.
