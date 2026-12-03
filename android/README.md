# Android packaging notes

1. Build native libs:
   ```bash
   cargo ndk -t arm64-v8a -t armeabi-v7a -o android/app/src/main/jniLibs build --release
   ```

2. Open `android/` in Android Studio or use Gradle to assemble the APK.

3. Orientation is locked to **landscape** in the manifest.

4. For a more complete Bevy Android pipeline, see:
   - Bevy mobile examples
   - `cargo-apk` / `xbuild`
