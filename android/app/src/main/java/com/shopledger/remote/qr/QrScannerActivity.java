package com.shopledger.remote.qr;

import android.Manifest;
import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.ImageFormat;
import android.graphics.Matrix;
import android.graphics.RectF;
import android.graphics.SurfaceTexture;
import android.hardware.camera2.CameraAccessException;
import android.hardware.camera2.CameraCaptureSession;
import android.hardware.camera2.CameraCharacteristics;
import android.hardware.camera2.CameraDevice;
import android.hardware.camera2.CameraManager;
import android.hardware.camera2.CaptureRequest;
import android.hardware.camera2.params.StreamConfigurationMap;
import android.media.Image;
import android.media.ImageReader;
import android.os.Bundle;
import android.os.Handler;
import android.os.HandlerThread;
import android.util.Size;
import android.view.Gravity;
import android.view.Surface;
import android.view.TextureView;
import android.view.WindowManager;
import android.widget.Button;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;

import com.google.zxing.BarcodeFormat;
import com.google.zxing.BinaryBitmap;
import com.google.zxing.DecodeHintType;
import com.google.zxing.LuminanceSource;
import com.google.zxing.PlanarYUVLuminanceSource;
import com.google.zxing.common.HybridBinarizer;
import com.google.zxing.qrcode.QRCodeReader;

import java.nio.ByteBuffer;
import java.util.EnumMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicBoolean;

/**
 * Full-screen camera scanner that decodes one QR code and returns its text
 * to the caller.
 *
 * <p>Result contract: on a successful scan the activity finishes with
 * {@link #RESULT_OK} and the decoded text in {@link #EXTRA_TEXT}. Cancelling
 * (back button, Cancel button) finishes with {@link #RESULT_CANCELED} and no
 * extras. Camera permission denial, a missing camera, or a camera failure
 * also finishes with {@link #RESULT_CANCELED}, with a human-readable reason
 * in {@link #EXTRA_ERROR}. Read results with {@link #resultText(Intent)} and
 * {@link #resultError(Intent)}, both null-safe.
 *
 * <p>This activity requests the CAMERA permission itself (and finishes if it
 * is denied) and sets {@code FLAG_SECURE}, since scanned pairing links are
 * secrets. The host app must still declare the permission and this activity
 * in its manifest (see the integration notes left for the app wiring) and put
 * ZXing core on the classpath: {@code com.google.zxing:zxing-core} is
 * Apache-2.0 licensed, so keep its NOTICE attribution when the dependency is
 * added to the build. Everything else used here is platform Camera2, so no
 * AndroidX, CameraX, or Google Play services are required.
 *
 * <p>Launch with {@link #createIntent(Context)} via
 * {@code startActivityForResult} (the pattern this app already uses; there is
 * no AndroidX Activity Result API in the current build).
 */
public final class QrScannerActivity extends Activity {

    public static final String EXTRA_TEXT = "com.shopledger.remote.qr.extra.TEXT";
    public static final String EXTRA_ERROR = "com.shopledger.remote.qr.extra.ERROR";

    private static final int REQUEST_CAMERA_PERMISSION = 1;

    private TextureView preview;
    private Button torchButton;
    private CameraDevice camera;
    private CameraCaptureSession session;
    private ImageReader reader;
    private Surface previewSurface;
    private HandlerThread cameraThread;
    private Handler cameraHandler;
    private Size captureSize;
    private int sensorOrientation = 90;
    private boolean torchOn;
    private boolean resumed;
    private boolean opening;
    private boolean permissionRequested;
    private volatile boolean finished;
    private final AtomicBoolean decoding = new AtomicBoolean(false);
    private final ExecutorService decodeExecutor = Executors.newSingleThreadExecutor();
    private final QRCodeReader qrReader = new QRCodeReader();

    public static Intent createIntent(Context context) {
        return new Intent(context, QrScannerActivity.class);
    }

    /** Decoded text from a finished scan, or null if the result carries none. */
    public static String resultText(Intent data) {
        return data == null ? null : data.getStringExtra(EXTRA_TEXT);
    }

    /** Failure reason from a cancelled scan, or null if none was recorded. */
    public static String resultError(Intent data) {
        return data == null ? null : data.getStringExtra(EXTRA_ERROR);
    }

    @Override protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);

        FrameLayout root = new FrameLayout(this);
        root.setBackgroundColor(0xFF000000);

        preview = new TextureView(this);
        preview.setOpaque(true);
        root.addView(preview, new FrameLayout.LayoutParams(-1, -1));

        TextView hint = new TextView(this);
        hint.setText("Point at the pairing QR code shown on the computer");
        hint.setTextColor(0xFFFFFFFF);
        hint.setTextSize(16);
        hint.setGravity(Gravity.CENTER);
        hint.setPadding(dp(16), dp(10), dp(16), dp(10));
        hint.setBackgroundColor(0x99000000);
        FrameLayout.LayoutParams hintParams = new FrameLayout.LayoutParams(-1, -2, Gravity.TOP);
        hintParams.setMargins(dp(12), dp(12), dp(12), 0);
        root.addView(hint, hintParams);

        LinearLayout controls = new LinearLayout(this);
        controls.setOrientation(LinearLayout.HORIZONTAL);
        controls.setPadding(dp(12), dp(10), dp(12), dp(16));

        torchButton = new Button(this);
        torchButton.setText("Flashlight");
        torchButton.setAllCaps(false);
        torchButton.setMinHeight(dp(52));
        torchButton.setOnClickListener(clicked -> {
            torchOn = !torchOn;
            torchButton.setText(torchOn ? "Flashlight on" : "Flashlight");
            updateRepeatingRequest();
        });
        controls.addView(torchButton, new LinearLayout.LayoutParams(0, -2, 1));

        Button cancel = new Button(this);
        cancel.setText("Cancel");
        cancel.setAllCaps(false);
        cancel.setMinHeight(dp(52));
        cancel.setOnClickListener(clicked -> finish());
        LinearLayout.LayoutParams cancelParams = new LinearLayout.LayoutParams(0, -2, 1);
        cancelParams.setMarginStart(dp(12));
        controls.addView(cancel, cancelParams);

        FrameLayout.LayoutParams controlsParams =
                new FrameLayout.LayoutParams(-1, -2, Gravity.BOTTOM);
        root.addView(controls, controlsParams);
        setContentView(root);

        preview.setSurfaceTextureListener(new TextureView.SurfaceTextureListener() {
            @Override public void onSurfaceTextureAvailable(SurfaceTexture texture, int width, int height) {
                if (resumed && hasCameraPermission()) openCamera(texture);
            }

            @Override public void onSurfaceTextureSizeChanged(SurfaceTexture texture, int width, int height) {
                configureTransform(width, height);
            }

            @Override public boolean onSurfaceTextureDestroyed(SurfaceTexture texture) {
                closeCamera();
                return true;
            }

            @Override public void onSurfaceTextureUpdated(SurfaceTexture texture) {
            }
        });
    }

    @Override protected void onResume() {
        super.onResume();
        resumed = true;
        if (hasCameraPermission()) {
            startCameraThread();
            SurfaceTexture texture = preview.isAvailable() ? preview.getSurfaceTexture() : null;
            if (texture != null) openCamera(texture);
        } else if (!permissionRequested) {
            permissionRequested = true;
            requestPermissions(new String[]{Manifest.permission.CAMERA}, REQUEST_CAMERA_PERMISSION);
        }
    }

    @Override protected void onPause() {
        resumed = false;
        closeCamera();
        stopCameraThread();
        super.onPause();
    }

    @Override protected void onDestroy() {
        decodeExecutor.shutdownNow();
        super.onDestroy();
    }

    @Override public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] grantResults) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults);
        if (requestCode != REQUEST_CAMERA_PERMISSION) return;
        if (grantResults.length > 0 && grantResults[0] == PackageManager.PERMISSION_GRANTED) {
            startCameraThread();
            if (resumed && preview.isAvailable()) openCamera(preview.getSurfaceTexture());
        } else {
            finishWithError("Camera permission is required to scan the pairing QR code. "
                    + "Enable it in Settings, or paste the pairing link into the app instead.");
        }
    }

    private boolean hasCameraPermission() {
        return checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED;
    }

    private void startCameraThread() {
        if (cameraThread != null) return;
        cameraThread = new HandlerThread("shopledger-qr-camera");
        cameraThread.start();
        cameraHandler = new Handler(cameraThread.getLooper());
    }

    private void stopCameraThread() {
        if (cameraThread != null) {
            cameraThread.quitSafely();
            cameraThread = null;
            cameraHandler = null;
        }
    }

    private void openCamera(SurfaceTexture surfaceTexture) {
        if (camera != null || opening || !resumed || finished) return;
        try {
            CameraManager manager = getSystemService(CameraManager.class);
            if (manager == null) {
                finishWithError("No camera service is available on this device.");
                return;
            }
            String chosenId = null;
            String fallbackId = null;
            CameraCharacteristics chosenCharacteristics = null;
            CameraCharacteristics fallbackCharacteristics = null;
            for (String id : manager.getCameraIdList()) {
                CameraCharacteristics characteristics = manager.getCameraCharacteristics(id);
                if (fallbackId == null) {
                    fallbackId = id;
                    fallbackCharacteristics = characteristics;
                }
                Integer facing = characteristics.get(CameraCharacteristics.LENS_FACING);
                if (facing != null && facing == CameraCharacteristics.LENS_FACING_BACK) {
                    chosenId = id;
                    chosenCharacteristics = characteristics;
                    break;
                }
                if (facing != null && facing == CameraCharacteristics.LENS_FACING_FRONT && chosenId == null) {
                    chosenId = id;
                    chosenCharacteristics = characteristics;
                }
            }
            if (chosenId == null) {
                chosenId = fallbackId;
                chosenCharacteristics = fallbackCharacteristics;
            }
            if (chosenId == null || chosenCharacteristics == null) {
                finishWithError("This device has no camera to scan with.");
                return;
            }
            Integer orientation = chosenCharacteristics.get(CameraCharacteristics.SENSOR_ORIENTATION);
            sensorOrientation = orientation == null ? 90 : orientation;
            StreamConfigurationMap configurationMap =
                    chosenCharacteristics.get(CameraCharacteristics.SCALER_STREAM_CONFIGURATION_MAP);
            if (configurationMap == null) {
                finishWithError("This device has no usable camera configuration.");
                return;
            }
            captureSize = chooseCaptureSize(configurationMap.getOutputSizes(ImageFormat.YUV_420_888));
            surfaceTexture.setDefaultBufferSize(captureSize.getWidth(), captureSize.getHeight());
            reader = ImageReader.newInstance(
                    captureSize.getWidth(), captureSize.getHeight(), ImageFormat.YUV_420_888, 3);
            reader.setOnImageAvailableListener(this::onImageAvailable, cameraHandler);
            if (checkSelfPermission(Manifest.permission.CAMERA) != PackageManager.PERMISSION_GRANTED) {
                finishWithError("Camera permission is required to scan the pairing code. You can paste the pairing link instead.");
                return;
            }
            opening = true;
            manager.openCamera(chosenId, new CameraDevice.StateCallback() {
                @Override public void onOpened(CameraDevice device) {
                    opening = false;
                    camera = device;
                    if (!resumed || finished || !preview.isAvailable()) {
                        closeCamera();
                        return;
                    }
                    startSession(preview.getSurfaceTexture());
                }

                @Override public void onDisconnected(CameraDevice device) {
                    opening = false;
                    device.close();
                    if (camera == device) camera = null;
                    if (!finished && resumed) finishWithError("The camera was disconnected while scanning.");
                }

                @Override public void onError(CameraDevice device, int error) {
                    opening = false;
                    device.close();
                    if (camera == device) camera = null;
                    if (!finished && resumed) finishWithError("The camera could not be opened. Close other camera apps and try again.");
                }
            }, cameraHandler);
        } catch (CameraAccessException | RuntimeException error) {
            opening = false;
            finishWithError("The camera could not be opened. Close other camera apps and try again.");
        }
    }

    private void startSession(SurfaceTexture surfaceTexture) {
        try {
            previewSurface = new Surface(surfaceTexture);
            List<Surface> surfaces = List.of(previewSurface, reader.getSurface());
            session = null;
            camera.createCaptureSession(surfaces, new CameraCaptureSession.StateCallback() {
                @Override public void onConfigured(CameraCaptureSession configured) {
                    if (!resumed || camera == null) {
                        configured.close();
                        return;
                    }
                    session = configured;
                    updateRepeatingRequest();
                }

                @Override public void onConfigureFailed(CameraCaptureSession failed) {
                    if (!finished && resumed) finishWithError("The camera preview could not be started.");
                }
            }, cameraHandler);
        } catch (CameraAccessException | RuntimeException error) {
            if (!finished && resumed) finishWithError("The camera preview could not be started.");
        }
    }

    private void updateRepeatingRequest() {
        if (camera == null || session == null || previewSurface == null) return;
        try {
            CaptureRequest.Builder builder = camera.createCaptureRequest(CameraDevice.TEMPLATE_PREVIEW);
            builder.addTarget(previewSurface);
            builder.addTarget(reader.getSurface());
            builder.set(CaptureRequest.CONTROL_MODE, CaptureRequest.CONTROL_MODE_AUTO);
            builder.set(CaptureRequest.CONTROL_AF_MODE, CaptureRequest.CONTROL_AF_MODE_CONTINUOUS_PICTURE);
            builder.set(CaptureRequest.CONTROL_AE_MODE, CaptureRequest.CONTROL_AE_MODE_ON);
            builder.set(CaptureRequest.FLASH_MODE,
                    torchOn ? CaptureRequest.FLASH_MODE_TORCH : CaptureRequest.FLASH_MODE_OFF);
            session.setRepeatingRequest(builder.build(), null, cameraHandler);
        } catch (CameraAccessException | RuntimeException error) {
            if (!finished && resumed) finishWithError("The camera preview could not be started.");
        }
    }

    private void onImageAvailable(ImageReader imageReader) {
        Image image;
        try {
            image = imageReader.acquireLatestImage();
        } catch (RuntimeException error) {
            return;
        }
        if (image == null) return;
        int frameWidth = image.getWidth();
        int frameHeight = image.getHeight();
        if (finished || !decoding.compareAndSet(false, true)) {
            image.close();
            return;
        }
        byte[] luminance;
        try {
            luminance = copyLuminance(image);
        } catch (RuntimeException error) {
            luminance = null;
        } finally {
            image.close();
        }
        if (luminance == null) {
            decoding.set(false);
            return;
        }
        byte[] frame = luminance;
        try {
            decodeExecutor.execute(() -> {
                String text;
                try {
                    text = decodeFrame(frame, frameWidth, frameHeight);
                } finally {
                    decoding.set(false);
                }
                if (text != null && !text.isEmpty()) onDecoded(text);
            });
        } catch (RuntimeException error) {
            decoding.set(false);
        }
    }

    private String decodeFrame(byte[] luminance, int frameWidth, int frameHeight) {
        int degrees = (sensorOrientation - displayRotationDegrees() + 360) % 360;
        byte[] data = luminance;
        int width = frameWidth;
        int height = frameHeight;
        if (degrees == 90 || degrees == 270) {
            data = rotate90Clockwise(luminance, frameWidth, frameHeight);
            width = frameHeight;
            height = frameWidth;
        }
        String text = tryDecode(data, width, height, 0, 0, width, height);
        if (text == null) text = tryDecode(data, width, height, width / 6, height / 6, width * 2 / 3, height * 2 / 3);
        if (text == null) text = tryDecode(data, width, height, width / 4, height / 4, width / 2, height / 2);
        return text;
    }

    private String tryDecode(byte[] data, int width, int height, int left, int top, int cropWidth, int cropHeight) {
        try {
            LuminanceSource source =
                    new PlanarYUVLuminanceSource(data, width, height, left, top, cropWidth, cropHeight, false);
            BinaryBitmap bitmap = new BinaryBitmap(new HybridBinarizer(source));
            Map<DecodeHintType, Object> hints = new EnumMap<>(DecodeHintType.class);
            hints.put(DecodeHintType.POSSIBLE_FORMATS, List.of(BarcodeFormat.QR_CODE));
            hints.put(DecodeHintType.CHARACTER_SET, "UTF-8");
            hints.put(DecodeHintType.TRY_HARDER, Boolean.TRUE);
            return qrReader.decode(bitmap, hints).getText();
        } catch (Exception error) {
            return null;
        }
    }

    private static byte[] copyLuminance(Image image) {
        Image.Plane plane = image.getPlanes()[0];
        int width = image.getWidth();
        int height = image.getHeight();
        int rowStride = plane.getRowStride();
        int pixelStride = plane.getPixelStride();
        byte[] luminance = new byte[width * height];
        ByteBuffer buffer = plane.getBuffer();
        if (pixelStride == 1 && rowStride == width) {
            ByteBuffer duplicate = buffer.duplicate();
            duplicate.get(luminance);
        } else {
            for (int y = 0; y < height; y++) {
                int rowOffset = y * rowStride;
                int outOffset = y * width;
                for (int x = 0; x < width; x++)
                    luminance[outOffset + x] = buffer.get(rowOffset + x * pixelStride);
            }
        }
        return luminance;
    }

    private static byte[] rotate90Clockwise(byte[] source, int width, int height) {
        byte[] rotated = new byte[source.length];
        for (int y = 0; y < height; y++)
            for (int x = 0; x < width; x++)
                rotated[x * height + (height - 1 - y)] = source[y * width + x];
        return rotated;
    }

    private void onDecoded(String text) {
        runOnUiThread(() -> {
            if (finished || isFinishing() || isDestroyed()) return;
            finished = true;
            setResult(RESULT_OK, new Intent().putExtra(EXTRA_TEXT, text));
            Toast.makeText(this, "Pairing link scanned.", Toast.LENGTH_SHORT).show();
            finish();
        });
    }

    private void finishWithError(String message) {
        runOnUiThread(() -> {
            if (finished || isFinishing() || isDestroyed()) return;
            finished = true;
            setResult(RESULT_CANCELED, new Intent().putExtra(EXTRA_ERROR, message));
            Toast.makeText(this, message, Toast.LENGTH_LONG).show();
            finish();
        });
    }

    private void closeCamera() {
        if (session != null) {
            try { session.close(); } catch (RuntimeException ignored) { }
            session = null;
        }
        if (camera != null) {
            try { camera.close(); } catch (RuntimeException ignored) { }
            camera = null;
        }
        opening = false;
        if (reader != null) {
            try {
                reader.setOnImageAvailableListener(null, null);
                reader.close();
            } catch (RuntimeException ignored) { }
            reader = null;
        }
        if (previewSurface != null) {
            previewSurface.release();
            previewSurface = null;
        }
    }

    private void configureTransform(int viewWidth, int viewHeight) {
        if (preview == null || captureSize == null || viewWidth == 0 || viewHeight == 0) return;
        int rotation = displayRotationDegrees();
        Matrix matrix = new Matrix();
        RectF viewRect = new RectF(0, 0, viewWidth, viewHeight);
        RectF bufferRect = new RectF(0, 0, captureSize.getHeight(), captureSize.getWidth());
        float centerX = viewRect.centerX();
        float centerY = viewRect.centerY();
        if (rotation == 90 || rotation == 270) {
            bufferRect.offset(centerX - bufferRect.centerX(), centerY - bufferRect.centerY());
            matrix.setRectToRect(viewRect, bufferRect, Matrix.ScaleToFit.FILL);
            float scale = Math.max(
                    (float) viewHeight / captureSize.getHeight(),
                    (float) viewWidth / captureSize.getWidth());
            matrix.postScale(scale, scale, centerX, centerY);
            matrix.postRotate(rotation - 180, centerX, centerY);
        } else if (rotation == 180) {
            matrix.postRotate(180, centerX, centerY);
        }
        preview.setTransform(matrix);
    }

    private int displayRotationDegrees() {
        int rotation = Surface.ROTATION_0;
        android.view.Display display = preview == null ? null : preview.getDisplay();
        if (display != null) {
            rotation = display.getRotation();
        } else {
            WindowManager windowManager = getSystemService(WindowManager.class);
            if (windowManager != null) rotation = windowManager.getDefaultDisplay().getRotation();
        }
        return rotation * 90;
    }

    private static Size chooseCaptureSize(Size[] sizes) {
        long targetArea = 1280L * 960L;
        Size best = null;
        long bestDifference = Long.MAX_VALUE;
        for (Size size : sizes) {
            if (size.getWidth() > 1920 || size.getHeight() > 1440) continue;
            long difference = Math.abs((long) size.getWidth() * size.getHeight() - targetArea);
            if (difference < bestDifference) {
                bestDifference = difference;
                best = size;
            }
        }
        if (best != null) return best;
        for (Size size : sizes) {
            long difference = Math.abs((long) size.getWidth() * size.getHeight() - targetArea);
            if (difference < bestDifference) {
                bestDifference = difference;
                best = size;
            }
        }
        return best != null ? best : new Size(1280, 960);
    }

    private int dp(int size) {
        return Math.round(size * getResources().getDisplayMetrics().density);
    }
}
