package io.github.mobereal.bloomfall;

import android.app.AlertDialog;
import android.app.NativeActivity;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.pm.PackageInstaller;
import android.graphics.Insets;
import android.media.AudioManager;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.Settings;
import android.view.DisplayCutout;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.window.OnBackInvokedDispatcher;
import java.io.File;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.file.Files;
import java.util.UUID;

/** The Android side of the game: full screen, Back, the clipboard and installing updates. src/lib.rs calls the public methods from its own thread. */
public class MainActivity extends NativeActivity {
    /** Different every time, so that before Android 13 no other app can pretend to be the installer. */
    private final String answer = "io.github.mobereal.bloomfall.INSTALL." + UUID.randomUUID();
    private volatile int top, bottom;
    private volatile long backs;
    /** What Android says about an update: that the player has to confirm it, or that it failed. After a success the game is no longer running. */
    private final BroadcastReceiver installer = new BroadcastReceiver() {
        @Override
        @SuppressWarnings("deprecation")
        public void onReceive(Context c, Intent i) {
            int s = i.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
            if (s == PackageInstaller.STATUS_PENDING_USER_ACTION) startActivity(i.<Intent>getParcelableExtra(Intent.EXTRA_INTENT));
            else if (s != PackageInstaller.STATUS_SUCCESS && s != PackageInstaller.STATUS_FAILURE_ABORTED) tell("Android could not install the update.\n\n" + i.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE));
        }
    };

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        setVolumeControlStream(AudioManager.STREAM_MUSIC);
        WindowManager.LayoutParams a = getWindow().getAttributes();
        a.layoutInDisplayCutoutMode = Build.VERSION.SDK_INT >= 30 ? WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS : WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
        getWindow().setAttributes(a);
        getWindow().getDecorView().setOnApplyWindowInsetsListener((v, all) -> {
            if (Build.VERSION.SDK_INT >= 30) {
                Insets i = all.getInsets(WindowInsets.Type.displayCutout() | WindowInsets.Type.systemBars());
                top = i.top; bottom = i.bottom;
            } else {
                DisplayCutout c = all.getDisplayCutout();
                top = c == null ? 0 : c.getSafeInsetTop(); bottom = c == null ? 0 : c.getSafeInsetBottom();
            }
            return v.onApplyWindowInsets(all);
        });
        if (Build.VERSION.SDK_INT >= 33) getOnBackInvokedDispatcher().registerOnBackInvokedCallback(OnBackInvokedDispatcher.PRIORITY_DEFAULT, () -> backs++);
        IntentFilter f = new IntentFilter(answer);
        if (Build.VERSION.SDK_INT >= 33) registerReceiver(installer, f, Context.RECEIVER_NOT_EXPORTED); else registerReceiver(installer, f);
        full();
    }

    @Override
    protected void onDestroy() {
        unregisterReceiver(installer);
        super.onDestroy();
    }

    @Override
    public void onWindowFocusChanged(boolean here) {
        super.onWindowFocusChanged(here);
        if (here) full();
    }

    @SuppressWarnings("deprecation")
    private void full() {
        if (Build.VERSION.SDK_INT >= 30) {
            getWindow().setDecorFitsSystemWindows(false);
            WindowInsetsController c = getWindow().getInsetsController();
            if (c == null) return;
            c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            c.hide(WindowInsets.Type.systemBars());
        } else {
            getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
        }
    }

    /** From the lowest bit up: covered at the top (12 bits) and the bottom (12), animations off (1), how often Back was used. */
    public long look() {
        boolean calm = Settings.Global.getFloat(getContentResolver(), Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f;
        return Math.min(top, 4095) | (long) Math.min(bottom, 4095) << 12 | (calm ? 1L : 0L) << 24 | backs << 25;
    }

    public void leave() { runOnUiThread(() -> moveTaskToBack(true)); }

    public void copy(String s) { runOnUiThread(() -> getSystemService(ClipboardManager.class).setPrimaryClip(ClipData.newPlainText("Bloomfall", s))); }

    public String paste() {
        ClipData c = getSystemService(ClipboardManager.class).getPrimaryClip();
        CharSequence s = c == null || c.getItemCount() == 0 ? null : c.getItemAt(0).coerceToText(this);
        return s == null ? "" : s.toString();
    }

    /** Hands a downloaded version to Android, which checks that it has the same signature and asks the player. */
    public void install(String path) {
        File f = new File(path);
        PackageInstaller all = getPackageManager().getPackageInstaller();
        int id = -1;
        try {
            PackageInstaller.SessionParams p = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);
            p.setAppPackageName(getPackageName());
            p.setSize(f.length());
            for (PackageInstaller.SessionInfo old : all.getMySessions()) all.abandonSession(old.getSessionId());
            id = all.createSession(p);
            try (PackageInstaller.Session s = all.openSession(id)) {
                try (OutputStream out = s.openWrite("bloomfall", 0, f.length())) { Files.copy(f.toPath(), out); s.fsync(out); }
                // Android fills in its answer, so the intent has to be changeable
                int how = PendingIntent.FLAG_UPDATE_CURRENT | (Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0);
                s.commit(PendingIntent.getBroadcast(this, id, new Intent(answer).setPackage(getPackageName()), how).getIntentSender());
            }
        } catch (IOException | RuntimeException e) {
            if (id >= 0) try { all.abandonSession(id); } catch (RuntimeException gone) { }
            tell("The update could not be installed.\n\n" + e.getMessage());
        } finally {
            f.delete();
        }
    }

    public void page(String url) { runOnUiThread(() -> { try { startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url))); } catch (RuntimeException e) { tell(url); } }); }

    /** A message that doesn't end the game. */
    private void tell(String s) { runOnUiThread(() -> new AlertDialog.Builder(this).setTitle("Bloomfall").setMessage(s).setPositiveButton("OK", null).show()); }

    public void fail(String s) {
        runOnUiThread(() -> new AlertDialog.Builder(this).setTitle("Bloomfall").setMessage(s).setCancelable(false).setPositiveButton("Close", (d, w) -> finishAndRemoveTask()).show());
    }
}
