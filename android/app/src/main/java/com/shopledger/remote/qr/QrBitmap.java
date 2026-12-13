package com.shopledger.remote.qr;

import android.graphics.Bitmap;

import java.util.Objects;

/**
 * Renders a {@link QrCode} to an Android {@link Bitmap}.
 *
 * <p>The bitmap includes the four-module quiet zone scanners require, uses
 * pure black modules on white, and scales by whole modules only (no
 * interpolation), so modules stay crisp at any size. If the requested size
 * is smaller than one pixel per module, the result is larger than requested
 * (one pixel per module plus quiet zone) rather than a blurred or unscannable
 * reduction.
 */
public final class QrBitmap {

    private static final int QUIET_ZONE_MODULES = 4;
    private static final int MAX_SIZE_PX = 4096;
    private static final int DARK = 0xFF000000;
    private static final int LIGHT = 0xFFFFFFFF;

    private QrBitmap() {
    }

    /** Encodes text at {@link QrCode.ErrorCorrectionLevel#MEDIUM} and renders it. */
    public static Bitmap render(String text, int requestedSizePx) {
        return render(text, QrCode.ErrorCorrectionLevel.MEDIUM, requestedSizePx);
    }

    /** Encodes text at the given level and renders it. */
    public static Bitmap render(String text, QrCode.ErrorCorrectionLevel level, int requestedSizePx) {
        return render(QrCode.encode(text, level), requestedSizePx);
    }

    /** Renders an already-encoded symbol to approximately the requested pixel size. */
    public static Bitmap render(QrCode code, int requestedSizePx) {
        Objects.requireNonNull(code, "code");
        if (requestedSizePx <= 0 || requestedSizePx > MAX_SIZE_PX)
            throw new IllegalArgumentException(
                    "Requested size must be between 1 and " + MAX_SIZE_PX + " pixels.");

        int modulesWithQuietZone = code.size() + 2 * QUIET_ZONE_MODULES;
        int scale = Math.max(1, requestedSizePx / modulesWithQuietZone);
        int outputSize = scale * modulesWithQuietZone;

        int[] pixels = new int[outputSize * outputSize];
        java.util.Arrays.fill(pixels, LIGHT);
        for (int y = 0; y < code.size(); y++) {
            for (int x = 0; x < code.size(); x++) {
                if (!code.isDark(x, y)) continue;
                int pixelX = (x + QUIET_ZONE_MODULES) * scale;
                int pixelY = (y + QUIET_ZONE_MODULES) * scale;
                for (int row = pixelY; row < pixelY + scale; row++) {
                    int offset = row * outputSize + pixelX;
                    for (int dx = 0; dx < scale; dx++) pixels[offset + dx] = DARK;
                }
            }
        }
        Bitmap bitmap = Bitmap.createBitmap(outputSize, outputSize, Bitmap.Config.ARGB_8888);
        bitmap.setPixels(pixels, 0, outputSize, 0, 0, outputSize, outputSize);
        return bitmap;
    }
}
