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
import java.net.Proxy;
import java.nio.charset.StandardCharsets;
import java.security.KeyStore;
import java.security.MessageDigest;
import java.security.SecureRandom;
import java.security.GeneralSecurityException;
import java.security.cert.CertificateException;
import java.security.cert.X509Certificate;
import java.util.Arrays;
import java.util.Locale;

import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;
import javax.net.ssl.HttpsURLConnection;
import javax.net.ssl.SSLContext;
import javax.net.ssl.X509TrustManager;
import javax.net.ssl.TrustManager;

final class RemoteApi {
    static final int RECEIPT_LIMIT = 8 * 1024 * 1024;
    static final int BACKUP_LIMIT = 64 * 1024 * 1024;
    private static final int JSON_LIMIT = 2 * 1024 * 1024;
    private static final String WRAP_KEY = "shopledger.device.wrap.v1";
    private final SharedPreferences prefs;

    RemoteApi(Context context) {
        prefs = context.getSharedPreferences("remote", Context.MODE_PRIVATE);
    }

    record Profile(String server, String id, String username, String pin) {
        Profile(String server, String id, String username) { this(server, id, username, ""); }
        Profile {
            server = checkOrigin(server);
            if (!id.matches("[a-f0-9]{32}") || username.trim().isEmpty()) {
                throw new IllegalArgumentException("Enter a valid device invitation and username.");
            }
            if (!pin.isEmpty()) {
                requireHex(pin, 64);
                String host = URI.create(server).getHost();
                if (!host.matches("(?:[0-9]{1,3}\\.){3}[0-9]{1,3}")) {
                    throw new IllegalArgumentException("LAN pairing requires a private IPv4 address.");
                }
                String[] octets = host.split("\\.");
                int a = Integer.parseInt(octets[0]), b = Integer.parseInt(octets[1]);
                if (!(a == 10 || a == 172 && b >= 16 && b <= 31 || a == 192 && b == 168)) {
                    throw new IllegalArgumentException("LAN pairing requires a private IPv4 address.");
                }
            }
        }
    }

    record Pairing(Profile profile, String secret) {}

    static Pairing parsePairing(String input, String username) {
        String invite = input.trim();
        if (utf8(invite).length > 4096) throw new IllegalArgumentException("The pairing invitation is too large.");
        int split = invite.indexOf('#');
        if (split >= 0 && !invite.startsWith("{")) {
            String fragment = invite.substring(split + 1);
            String server = invite.substring(0, split);
            if (fragment.matches("shopledger-lan-v1-[a-f0-9]{96}-[a-f0-9]{64}")) {
                String code = fragment.substring("shopledger-lan-v1-".length());
                return new Pairing(new Profile(server, code.substring(0, 32), username, code.substring(97)), code.substring(32, 96));
            }
            if (fragment.matches("shopledger-v1-[a-f0-9]{96}")) {
                String code = fragment.substring("shopledger-v1-".length());
                return new Pairing(new Profile(server, code.substring(0, 32), username), code.substring(32));
            }
        } else {
            try {
                JSONObject value = new JSONObject(invite);
                if (value.length() == 4 && value.getInt("version") == 1) {
                    String secret = value.getString("secret");
                    requireHex(secret, 64);
                    return new Pairing(new Profile(value.getString("server"), value.getString("id"), username), secret);
                }
            } catch (org.json.JSONException ignored) { }
        }
        throw new IllegalArgumentException("Paste the complete pairing link from ShopLedger on the computer.");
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
            return new Profile(value.getString("server"), value.getString("id"), value.getString("username"), value.optString("pin", ""));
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
            profile = new Profile(profile.server(), profile.id(), username, profile.pin());
        } else {
            Pairing parsed = parsePairing(invitation, username);
            profile = parsed.profile();
            secret = parsed.secret();
        }
        byte[] seed;
        try { seed = deviceSeed(profile, secret != null); }
        catch (GeneralSecurityException | java.security.ProviderException failure) {
            throw new IOException("Android could not unlock or store the device credential. Unlock the phone, then try again or generate a new pairing link.");
        }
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
        String challenge;
        try {
            challenge = json(profile, null, "POST", "/v1/auth/challenge", MainActivity.obj("device", profile.id())).optString("challenge");
        } catch (HttpError error) {
            if (error.code != 401) throw error;
            throw new IOException(secret == null ? "This device is no longer recognized. Create a new pairing link on the computer."
                    : "The host did not accept pairing. Check the remote password and use a fresh link from the running host.");
        }
        if (challenge.isEmpty()) throw new IOException("The address did not return a ShopLedger sign-in challenge.");
        requireHex(challenge, 64);
        String token = json(profile, null, "POST", "/v1/auth/login", MainActivity.obj(
                "device", profile.id(), "username", profile.username(), "password", password,
                "challenge", challenge, "signature", sign(key, loginProof(profile, challenge)))).optString("token");
        if (token.isEmpty()) throw new IOException("The address did not return a ShopLedger sign-in token.");
        requireHex(token, 64);
        if (!prefs.edit().putString("profile", MainActivity.obj("server", profile.server(),
                "id", profile.id(), "username", profile.username(), "pin", profile.pin()).toString()).commit()) {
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
            try { return out.size() == 0 ? new JSONObject() : new JSONObject(out.toString("UTF-8")); }
            catch (org.json.JSONException error) {
                throw new IOException("That address did not return a ShopLedger response. Check that the host is running and that the pairing link points to it.");
            }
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
        var url = URI.create(profile.server() + path.substring(1)).toURL();
        HttpsURLConnection http = (HttpsURLConnection) (profile.pin().isEmpty()
                ? url.openConnection() : url.openConnection(Proxy.NO_PROXY));
        try {
            if (!profile.pin().isEmpty()) {
                SSLContext tls = SSLContext.getInstance("TLS");
                tls.init(null, new TrustManager[]{new LanTrust(profile.pin())}, null);
                http.setSSLSocketFactory(tls.getSocketFactory());
            }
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

    static final class LanTrust implements X509TrustManager {
        private final String pin;
        LanTrust(String pin) { this.pin = pin; }

        @Override public void checkServerTrusted(X509Certificate[] chain, String authType) throws CertificateException {
            if (chain == null || chain.length == 0) throw new CertificateException("Missing ShopLedger LAN certificate.");
            chain[0].checkValidity();
            try {
                String actual = hex(MessageDigest.getInstance("SHA-256").digest(chain[0].getEncoded()));
                if (!MessageDigest.isEqual(utf8(pin), utf8(actual))) throw new CertificateException("ShopLedger LAN certificate does not match the pairing link.");
            } catch (java.security.NoSuchAlgorithmException error) {
                throw new CertificateException(error);
            }
        }

        @Override public void checkClientTrusted(X509Certificate[] chain, String authType) throws CertificateException {
            throw new CertificateException("Client TLS certificates are not used by ShopLedger.");
        }

        @Override public X509Certificate[] getAcceptedIssuers() { return new X509Certificate[0]; }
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
