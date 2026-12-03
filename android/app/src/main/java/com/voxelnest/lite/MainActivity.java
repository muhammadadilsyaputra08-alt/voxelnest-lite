package com.voxelnest.lite;

import android.app.NativeActivity;
import android.os.Bundle;
import android.view.WindowManager;

/**
 * Thin entry that can host a Bevy/Rust native library.
 * For production, prefer the activity pattern from Bevy Android examples
 * or cargo-apk generated project.
 */
public class MainActivity extends NativeActivity {
    static {
        System.loadLibrary("voxelnest_lite");
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
    }
}
