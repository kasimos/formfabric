# formfabric for Android

The Android app is FormPDF's frame with formfabric's names: a Kotlin app whose WebView shows formfabric's own window, served by formfabric's own engine running inside the app through Chaquopy on 127.0.0.1.

## Build

From the repository root:

```sh
export ANDROID_SDK_ROOT=/path/to/android-sdk
setup/build_android            # release-dist/formfabric-<version>-android-arm64.apk
```

`setup/build_android` builds the in-page engine and the window, builds the two Android wheels no index publishes (`pydantic-core` and formfabric's engine module `ffb-py`, without the `gpu` feature) with `setup/android_wheels.py`, stages the service, the `formfabric` Python package and the window for Chaquopy, writes the APK's `THIRD-PARTY-NOTICES.txt` with `setup/notices_android.py`, then runs Gradle.

| Item | Value |
| --- | --- |
| applicationId | `ai.nodemode.formfabric` |
| minSdk, targetSdk, compileSdk | 34, 35, 35 |
| ABI | arm64-v8a |
| Toolchain | AGP 8.13.2, Kotlin 2.2.21, Gradle 8.14.3, Chaquopy 17.2.0 with Python 3.13, NDK 28.2.13676358, Java 17 |
| Signing | `FORMAI_ANDROID_KEYSTORE`, `FORMAI_ANDROID_KEYSTORE_PASSWORD`, `FORMAI_ANDROID_KEY_ALIAS`, `FORMAI_ANDROID_KEY_PASSWORD` (the `FORMFABRIC_ANDROID_` names also work); the debug key otherwise |

## Files

| File | Holds |
| --- | --- |
| `MainActivity.kt` | the WebView, the form factor (`__FORM_PLATFORM__`), files in from VIEW and SEND (`content:` addresses only, up to 1 GiB), files out through the save sheet, the bridge `FormfabricAndroid` |
| `Engine.kt` | loads the data key with `FormSecretKey.load`, starts `formfabric_android.start(home, key)` and zeroes the key, publishes the address to `EngineProvider` and clears it when the engine stops, fails or ends |
| `Files.kt` | the app's data folder (`files/Formfabric`), the Inbox for shared files, copying out |
| `Termux.kt`, `EngineProvider.kt`, `SecretKey.kt` | the suite's shared files, unchanged but for the package line; `SecretKey.kt` wraps the data key that seals provider keys in `secrets.sealed` with an Android Keystore key, and if it cannot be unwrapped the engine does not start and the app shows why |

## What stays on the desktop

The terminal, Claude Code's chat, Cursor and Antigravity, and the GPU solver. Claude Code, Codex, OpenCode and Grok Build run in Termux when Termux allows it.
