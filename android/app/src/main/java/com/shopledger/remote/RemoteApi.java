package com.shopledger.remote;

import android.content.Context;
import android.content.SharedPreferences;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import android.util.Base64;

import org.bouncycastle.crypto.params.Ed25519PrivateKeyParameters;
import org.bouncycastle.crypto.signers.Ed25519Signer;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.URI;
import java.nio.charset.StandardCharsets;
import java.security.KeyStore;
import java.security.MessageDigest;
import java.security.SecureRandom;
import java.util.Arrays;
import java.util.Locale;

import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;
import javax.net.ssl.HttpsURLConnection;

final class RemoteApi {
    static final int RECEIPT_LIMIT = 8 * 1024 * 1024;
    static final int BACKUP_LIMIT = 64 * 1024 * 1024;
    private static final int JSON_LIMIT = 2 * 1024 * 1024;
    private static final String WRAP_KEY = "shopledger.device.wrap.v1";
    private final SharedPreferences prefs;

    RemoteApi(Context context) {
        prefs = context.getSharedPreferences("remote", Context.MODE_PRIVATE);
    }

    record Profile(String server, String id, String username) {
        Profile {
            server = checkOrigin(server);
            if (!id.matches("[a-f0-9]{32}") || username.trim().isEmpty()) {
                throw new IllegalArgumentException("Enter a valid device invitation and username.");
            }
        }
    }

    record Session(Profile profile, String token) {}

    static final class HttpError extends IOException {
        final int code;
        HttpError(int code) {
            super(switch (code) {
                case 401 -> "The server rejected the invitation, device, or sign-in, or the session expired.";
                case 403 -> "The server has not enabled this operation.";
                case 404 -> "This record or operation is not available on the server.";
                case 409 -> "The records changed or the server is busy. Refresh before trying again.";
                case 413 -> "The file or request is too large.";
                case 422 -> "The server could not accept these values. Check the dates, amounts, and selections.";
                case 429 -> "Too many sign-in attempts. Wait before trying again.";
                case 503 -> "The server could not complete the operation safely. Check the server before retrying.";
                default -> "The ShopLedger server returned HTTP " + code + ".";
            });
            this.code = code;
        }
    }

    static String checkOrigin(String server) {
        URI uri = URI.create(server);
        if (!"https".equals(uri.getScheme()) || uri.getHost() == null
                || uri.getRawUserInfo() != null || !"/".equals(uri.getRawPath())
                || uri.getRawQuery() != null || uri.getRawFragment() != null
                || uri.getPort() == 443 || uri.getPort() == 0 || uri.getPort() > 65535
                || !server.equals(server.toLowerCase(Locale.ROOT))
                || !server.equals("https://" + uri.getHost()
                        + (uri.getPort() == -1 ? "" : ":" + uri.getPort()) + "/")) {
            throw new IllegalArgumentException("The invitation must contain a canonical HTTPS server address.");
        }
        return server;
    }

    static String loginProof(Profile profile, String challenge) {
        return "shopledger-login-v1\n" + profile.server() + "\n" + profile.id() + "\n" + challenge;
    }

    static String enrollmentProof(Profile profile, String secret, String publicKey) {
        return "shopledger-enrollment-v1\n" + profile.server() + "\n" + profile.id() + "\n" + secret + "\n" + publicKey;
    }

    Profile savedProfile() {
        try {
            JSONObject value = new JSONObject(prefs.getString("profile", "{}"));
            return new Profile(value.getString("server"), value.getString("id"), value.getString("username"));
        } catch (Exception ignored) {
            return null;
        }
    }

    Session connect(String invitation, String username, String password) throws Exception {
        Profile profile;
        String secret = null;
        if (invitation.trim().isEmpty()) {
            profile = savedProfile();
            if (profile == null) throw new IllegalArgumentException("Paste a device invitation from your host.");
            profile = new Profile(profile.server(), profile.id(), username);
        } else {
            if (utf8(invitation).length > 4096) throw new IllegalArgumentException("The invitation is too large.");
            JSONObject invite;
            try {
                invite = new JSONObject(invitation);
                if (invite.length() != 4 || invite.getInt("version") != 1) throw new IllegalArgumentException();
                profile = new Profile(invite.getString("server"), invite.getString("id"), username);
                secret = invite.getString("secret");
                requireHex(secret, 64);
            } catch (Exception invalid) {
                throw new IllegalArgumentException("Paste the full, valid ShopLedger device invitation.");
            }
        }
        byte[] seed = deviceSeed(profile, secret != null);
        Ed25519PrivateKeyParameters key;
        try {
            key = new Ed25519PrivateKeyParameters(seed, 0);
        } finally {
            Arrays.fill(seed, (byte) 0);
        }
        if (secret != null) {
            String publicKey = hex(key.generatePublicKey().getEncoded());
            JSONObject request = MainActivity.obj("id", profile.id(), "secret", secret, "public_key", publicKey,
                    "signature", sign(key, enrollmentProof(profile, secret, publicKey)));
            try {
                json(profile, null, "POST", "/v1/auth/enroll",
                        MainActivity.obj("username", profile.username(), "password", password, "request", request));
            } catch (HttpError error) {
                // A used invitation can only recover with its original key and a valid sign-in.
                if (error.code != 401) throw error;
            }
        }
        String challenge = json(profile, null, "POST", "/v1/auth/challenge",
                MainActivity.obj("device", profile.id())).getString("challenge");
        requireHex(challenge, 64);
        String token = json(profile, null, "POST", "/v1/auth/login", MainActivity.obj(
                "device", profile.id(), "username", profile.username(), "password", password,
                "challenge", challenge, "signature", sign(key, loginProof(profile, challenge)))).getString("token");
        requireHex(token, 64);
        if (!prefs.edit().putString("profile", MainActivity.obj("server", profile.server(),
                "id", profile.id(), "username", profile.username()).toString()).commit()) {
            throw new IOException("Could not save the enrolled device profile.");
        }
        return new Session(profile, token);
    }

    private byte[] deviceSeed(Profile profile, boolean allowNew) throws Exception {
        String slot = "device." + hex(MessageDigest.getInstance("SHA-256")
                .digest(utf8(profile.server() + "\n" + profile.id())));
        String stored = prefs.getString(slot, null);
        KeyStore keys = KeyStore.getInstance("AndroidKeyStore");
        keys.load(null);
        SecretKey wrap = (SecretKey) keys.getKey(WRAP_KEY, null);
        Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
        if (stored != null) {
            if (wrap == null) throw new IOException("Device credential unavailable. Ask the host to revoke and re-enroll this phone.");
            byte[] packed = Base64.decode(stored, Base64.NO_WRAP);
            if (packed.length != 60) throw new IOException("Saved device credential is invalid.");
            cipher.init(Cipher.DECRYPT_MODE, wrap, new GCMParameterSpec(128, packed, 0, 12));
            cipher.updateAAD(utf8(slot));
            return cipher.doFinal(packed, 12, packed.length - 12);
        }
        if (!allowNew) throw new IOException("Device credential missing. Ask the host to re-enroll this phone.");
        if (wrap == null) {
            KeyGenerator generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore");
            generator.init(new KeyGenParameterSpec.Builder(WRAP_KEY, KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT)
                    .setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                    .setKeySize(256).build());
            wrap = generator.generateKey();
        }
        byte[] seed = new byte[32];
        new SecureRandom().nextBytes(seed);
        try {
            cipher.init(Cipher.ENCRYPT_MODE, wrap);
            cipher.updateAAD(utf8(slot));
            byte[] iv = cipher.getIV();
            if (iv.length != 12) throw new IOException("Unsupported Android Keystore IV.");
            byte[] encrypted = cipher.doFinal(seed);
            byte[] packed = Arrays.copyOf(iv, iv.length + encrypted.length);
            System.arraycopy(encrypted, 0, packed, iv.length, encrypted.length);
            if (!prefs.edit().putString(slot, Base64.encodeToString(packed, Base64.NO_WRAP)).commit()) {
                throw new IOException("Could not store the new device credential.");
            }
            return seed;
        } catch (Exception failure) {
            Arrays.fill(seed, (byte) 0);
            throw failure;
        }
    }

    static String sign(Ed25519PrivateKeyParameters key, String text) {
        byte[] message = utf8(text);
        try {
            Ed25519Signer signer = new Ed25519Signer();
            signer.init(true, key);
            signer.update(message, 0, message.length);
            return hex(signer.generateSignature());
        } finally {
            Arrays.fill(message, (byte) 0);
        }
    }

    JSONObject json(Session session, String method, String path, JSONObject payload) throws Exception {
        return json(session.profile(), session.token(), method, path, payload);
    }

    private JSONObject json(Profile profile, String token, String method, String path, JSONObject payload) throws Exception {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] body = payload == null ? null : utf8(payload.toString());
        try {
            exchange(profile, token, method, path, body, "application/json", out, JSON_LIMIT);
            return out.size() == 0 ? new JSONObject() : new JSONObject(out.toString("UTF-8"));
        } finally {
            if (body != null) Arrays.fill(body, (byte) 0);
        }
    }

    void file(Session session, String path, JSONObject payload, OutputStream out, int limit) throws Exception {
        byte[] body = payload == null ? null : utf8(payload.toString());
        try {
            exchange(session.profile(), session.token(), body == null ? "GET" : "POST", path,
                    body, "application/json", out, limit);
        } finally {
            if (body != null) Arrays.fill(body, (byte) 0);
        }
    }

    void upload(Session session, String path, byte[] bytes, String type) throws Exception {
        exchange(session.profile(), session.token(), "POST", path, bytes, type,
                new ByteArrayOutputStream(), JSON_LIMIT);
    }

    private static void exchange(Profile profile, String token, String method, String path, byte[] data,
                                 String type, OutputStream out, int limit) throws Exception {
        if (!path.matches("/v1/[A-Za-z0-9/_\\-.]+") || path.contains("..")) {
            throw new IllegalArgumentException("Invalid ShopLedger endpoint.");
        }
        HttpsURLConnection http = (HttpsURLConnection) URI.create(profile.server() + path.substring(1)).toURL().openConnection();
        try {
            http.setInstanceFollowRedirects(false);
            http.setUseCaches(false);
            http.setConnectTimeout(15_000);
            http.setReadTimeout(limit == BACKUP_LIMIT ? 120_000 : 30_000);
            http.setRequestMethod(method);
            if (token != null) http.setRequestProperty("Authorization", "Bearer " + token);
            if (data != null) {
                http.setRequestProperty("Content-Type", type);
                http.setFixedLengthStreamingMode(data.length);
                http.setDoOutput(true);
                try (OutputStream request = http.getOutputStream()) { request.write(data); }
            }
            int status = http.getResponseCode();
            if (status < 200 || status >= 300) throw new HttpError(status);
            if (status == 204) return;
            if (http.getContentLengthLong() > limit) throw new IOException("Server response is too large.");
            try (InputStream response = http.getInputStream()) { copyBounded(response, out, limit); }
        } finally {
            http.disconnect();
        }
    }

    static void copyBounded(InputStream in, OutputStream out, int limit) throws IOException {
        byte[] buffer = new byte[16 * 1024];
        int total = 0;
        for (int count; (count = in.read(buffer)) != -1;) {
            if (count > limit - total) throw new IOException("The file or response exceeds the size limit.");
            out.write(buffer, 0, count);
            total += count;
        }
    }

    static byte[] utf8(String value) { return value.getBytes(StandardCharsets.UTF_8); }

    private static void requireHex(String value, int length) {
        if (value.length() != length || !value.matches("[a-f0-9]+")) {
            throw new IllegalArgumentException("Invalid ShopLedger credential or server response.");
        }
    }

    static String hex(byte[] bytes) {
        final String digits = "0123456789abcdef";
        StringBuilder result = new StringBuilder(bytes.length * 2);
        for (byte b : bytes) result.append(digits.charAt((b & 255) >> 4)).append(digits.charAt(b & 15));
        return result.toString();
    }
}
