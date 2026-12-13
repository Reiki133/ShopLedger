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
import java.util.concurrent.atomic.AtomicReference;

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
    private static final String PASSWORD_KEY = "shopledger.remote.password.v1";
    private static final String PASSWORD_SLOT = "password.v1";
    private static final int GCM_IV_BYTES = 12;
    private static final int GCM_TAG_BYTES = 16;
    private static final String LAN_INVITE = "shopledger-lan-v1-";
    private static final String DIRECT_INVITE = "shopledger-direct-v1-";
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
                // Saved profiles carry only a pin, not the type of invitation used to pair.
                int[] ip = literalIpv4(URI.create(server).getHost());
                if (!lanIpv4(ip) && !publicIpv4(ip)) throw new IllegalArgumentException("Invalid pinned IPv4 address.");
            }
        }
    }

    private static int[] literalIpv4(String host) {
        String octet = "(?:0|[1-9][0-9]{0,2})";
        if (!host.matches("(?:" + octet + "\\.){3}" + octet)) {
            throw new IllegalArgumentException("Pinned pairing requires a literal IPv4 address.");
        }
        String[] parts = host.split("\\.");
        int[] ip = new int[4];
        for (int i = 0; i < ip.length; i++) {
            ip[i] = Integer.parseInt(parts[i]);
            if (ip[i] > 255) throw new IllegalArgumentException("Pinned pairing requires a literal IPv4 address.");
        }
        return ip;
    }

    private static boolean lanIpv4(int[] ip) {
        int a = ip[0], b = ip[1];
        return a == 10 || a == 172 && b >= 16 && b <= 31 || a == 192 && b == 168
                || a == 100 && b >= 64 && b <= 127;
    }

    private static boolean publicIpv4(int[] ip) {
        int a = ip[0], b = ip[1], c = ip[2];
        return !lanIpv4(ip) && a != 0 && a != 127 && a < 224 && !(a == 169 && b == 254)
                && !(a == 192 && b == 0 && (c == 0 || c == 2))
                && !(a == 198 && (b == 18 || b == 19 || b == 51 && c == 100))
                && !(a == 203 && b == 0 && c == 113);
    }

    record Pairing(Profile profile, String secret) {}

    private static final String PAIR_QR = "shopledger-pair-v1|";

    /** Certificate fingerprint seen on the first connection to a typed address. */
    static final AtomicReference<String> FIRST_USE_PIN = new AtomicReference<>();

    record PairingFields(String ip, String port, String secret) {}

    private static String originFor(String ip, int port) {
        return port == 443 ? "https://" + ip + "/" : "https://" + ip + ":" + port + "/";
    }

    private static int parsePort(String text) {
        int port;
        try {
            port = Integer.parseInt(text.trim());
        } catch (RuntimeException ignored) {
            throw new IllegalArgumentException("Enter a port between 1 and 65535.");
        }
        if (port < 1 || port > 65535) throw new IllegalArgumentException("Enter a port between 1 and 65535.");
        return port;
    }

    private static String[] secretKeyParts(String text) {
        String trimmed = text.trim();
        if (trimmed.matches("[a-f0-9]{32}-[a-f0-9]{64}")) {
            return new String[]{trimmed.substring(0, 32), trimmed.substring(33)};
        }
        if (trimmed.matches("[a-f0-9]{96}")) {
            return new String[]{trimmed.substring(0, 32), trimmed.substring(32)};
        }
        throw new IllegalArgumentException("Enter the secret key from the host, or scan its QR code.");
    }

    private static Pairing parsePairQr(String invite, String username) {
        String[] parts = invite.substring(PAIR_QR.length()).split("\\|", -1);
        if (parts.length != 6) throw new IllegalArgumentException("This QR code is not a ShopLedger pairing code.");
        String mode = parts[0], ip = parts[1], id = parts[3], secret = parts[4], pin = parts[5];
        requireHex(id, 32);
        requireHex(secret, 64);
        requireHex(pin, 64);
        int[] addr = literalIpv4(ip);
        if (mode.equals("direct")) {
            if (!publicIpv4(addr)) throw new IllegalArgumentException("Direct pairing requires a public IPv4 address.");
        } else if (mode.equals("lan")) {
            if (!lanIpv4(addr)) throw new IllegalArgumentException("LAN pairing requires a private LAN or VPN IPv4 address.");
        } else {
            throw new IllegalArgumentException("This QR code is not a ShopLedger pairing code.");
        }
        return new Pairing(new Profile(originFor(ip, parsePort(parts[2])), id, username, pin), secret);
    }

    /** Splits any pairing text (QR payload, link, or bare secret key) into fillable fields. */
    static PairingFields pairingFields(String input) {
        String text = input.trim();
        try {
            return new PairingFields("", "", secretKeyParts(text)[1]);
        } catch (IllegalArgumentException ignored) { }
        Pairing parsed = parsePairing(text, "pairing");
        URI uri = URI.create(parsed.profile().server());
        String port = uri.getPort() == -1 ? "443" : Integer.toString(uri.getPort());
        return new PairingFields(uri.getHost(), port, parsed.secret());
    }

    /**
     * Builds a pairing from typed fields. A bare secret key carries no address,
     * so the typed IP and port supply it; full links and QR payloads still work
     * when pasted into the secret field.
     */
    static Pairing pairingFor(String ip, String portText, String secretText, String username) {
        String text = secretText.trim();
        if (text.startsWith(PAIR_QR) || text.startsWith("{") || text.contains("#")) {
            return parsePairing(text, username);
        }
        String[] parts = secretKeyParts(text);
        String host = ip.trim();
        int[] addr;
        try {
            addr = literalIpv4(host);
        } catch (IllegalArgumentException ignored) {
            throw new IllegalArgumentException("Enter the shop computer's IPv4 address.");
        }
        if (!lanIpv4(addr) && !publicIpv4(addr)) {
            throw new IllegalArgumentException("Enter a private or public IPv4 address, not a reserved one.");
        }
        return new Pairing(new Profile(originFor(host, parsePort(portText)), parts[0], username), parts[1]);
    }

    static Pairing parsePairing(String input, String username) {
        String invite = input.trim();
        if (utf8(invite).length > 4096) throw new IllegalArgumentException("The pairing invitation is too large.");
        if (invite.startsWith(PAIR_QR)) return parsePairQr(invite, username);
        int split = invite.indexOf('#');
        if (split >= 0 && !invite.startsWith("{")) {
            String fragment = invite.substring(split + 1);
            String server = invite.substring(0, split);
            String prefix = fragment.startsWith(DIRECT_INVITE) ? DIRECT_INVITE : LAN_INVITE;
            if (fragment.matches(prefix + "[a-f0-9]{96}-[a-f0-9]{64}")) {
                String code = fragment.substring(prefix.length());
                Profile profile = new Profile(server, code.substring(0, 32), username, code.substring(97));
                boolean lan = lanIpv4(literalIpv4(URI.create(profile.server()).getHost()));
                if (prefix.equals(DIRECT_INVITE) && lan) {
                    throw new IllegalArgumentException("Direct pairing requires a public IPv4 address.");
                }
                if (prefix.equals(LAN_INVITE) && !lan) {
                    throw new IllegalArgumentException("LAN pairing requires a private LAN or VPN IPv4 address.");
                }
                return new Pairing(profile, code.substring(32, 96));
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
    record Connection(Session session, boolean passwordSaveFailed) {}

    static final class SavedPasswordError extends IOException {
        SavedPasswordError(String message) { super(message); }
    }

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

    boolean hasSavedPassword() { return prefs.contains(PASSWORD_SLOT); }

    boolean forgetPassword() { return prefs.edit().remove(PASSWORD_SLOT).commit(); }

    private SavedPasswordError discardPassword(String message) {
        if (!forgetPassword()) message += " Android could not confirm removal of the saved password.";
        return new SavedPasswordError(message);
    }

    static boolean canUseSavedPassword(Profile saved, String invitation, String username, boolean remember) {
        return remember && saved != null && invitation.trim().isEmpty() && saved.username().equals(username);
    }

    Connection connect(String ip, String port, String secretText, String username, String password, boolean remember) throws Exception {
        Profile saved = savedProfile();
        Profile profile;
        String secret = null;
        if (secretText.trim().isEmpty()) {
            if (saved == null) throw new IllegalArgumentException("Scan the QR code, or enter the shop IP address, port and secret key.");
            profile = new Profile(saved.server(), saved.id(), username, saved.pin());
        } else {
            Pairing parsed = pairingFor(ip, port, secretText, username);
            profile = parsed.profile();
            secret = parsed.secret();
        }
        boolean usingSaved = password.isEmpty();
        if (usingSaved) {
            if (!canUseSavedPassword(saved, secretText, username, remember) || !hasSavedPassword()) {
                throw new IllegalArgumentException("Enter the server password to connect.");
            }
            password = readPassword(profile);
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
            FIRST_USE_PIN.set(null);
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
            // A typed address pins the certificate it first connected to; every
            // later connection (including the sign-in below) must present it.
            if (profile.pin().isEmpty() && FIRST_USE_PIN.get() != null) {
                profile = new Profile(profile.server(), profile.id(), profile.username(), FIRST_USE_PIN.get());
            }
        }
        String challenge;
        try {
            challenge = json(profile, null, "POST", "/v1/auth/challenge", MainActivity.obj("device", profile.id())).optString("challenge");
        } catch (HttpError error) {
            if (error.code != 401) throw error;
            if (secret != null) {
                throw new IOException("The host did not accept pairing. Check the remote password and use a fresh link from the running host.");
            }
            String detail = "This device is no longer recognized. Create a new pairing link on the computer.";
            // The challenge is device-specific and does not use the username or password.
            if (hasSavedPassword()) throw discardPassword(detail);
            throw new IOException(detail);
        }
        if (challenge.isEmpty()) throw new IOException("The address did not return a ShopLedger sign-in challenge.");
        requireHex(challenge, 64);
        String token;
        try {
            token = json(profile, null, "POST", "/v1/auth/login", MainActivity.obj(
                    "device", profile.id(), "username", profile.username(), "password", password,
                    "challenge", challenge, "signature", sign(key, loginProof(profile, challenge)))).optString("token");
        } catch (HttpError error) {
            if (usingSaved && error.code == 401) {
                throw discardPassword("The host rejected the saved sign-in. Enter the current server password to try again.");
            }
            throw error;
        }
        if (token.isEmpty()) throw new IOException("The address did not return a ShopLedger sign-in token.");
        requireHex(token, 64);
        SharedPreferences.Editor settings = prefs.edit().putString("profile", MainActivity.obj("server", profile.server(),
                "id", profile.id(), "username", profile.username(), "pin", profile.pin()).toString());
        boolean passwordSaveFailed = false;
        if (!usingSaved) {
            settings.remove(PASSWORD_SLOT);
            if (remember) {
                try {
                    settings.putString(PASSWORD_SLOT, Base64.encodeToString(
                            encryptPassword(wrapKey(androidKeys(), PASSWORD_KEY, true), profile, password), Base64.NO_WRAP));
                } catch (GeneralSecurityException | IOException | java.security.ProviderException error) {
                    passwordSaveFailed = true;
                }
            }
        }
        if (!settings.commit()) {
            throw new IOException("Could not save the enrolled device profile.");
        }
        return new Connection(new Session(profile, token), passwordSaveFailed);
    }

    private String readPassword(Profile profile) throws SavedPasswordError {
        try {
            SecretKey key = wrapKey(androidKeys(), PASSWORD_KEY, false);
            if (key == null) throw new GeneralSecurityException();
            return decryptPassword(key, profile, Base64.decode(prefs.getString(PASSWORD_SLOT, ""), Base64.NO_WRAP));
        } catch (GeneralSecurityException | IOException | RuntimeException error) {
            throw discardPassword("Android could not unlock the saved password. Enter the server password to connect.");
        }
    }

    private static byte[] passwordAad(Profile profile) {
        return utf8(PASSWORD_SLOT + "\n" + profile.server() + "\n" + profile.id() + "\n" + profile.pin() + "\n" + profile.username());
    }

    static byte[] encryptPassword(SecretKey key, Profile profile, String password) throws GeneralSecurityException {
        Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
        cipher.init(Cipher.ENCRYPT_MODE, key);
        cipher.updateAAD(passwordAad(profile));
        byte[] iv = cipher.getIV();
        if (iv.length != GCM_IV_BYTES) throw new GeneralSecurityException("Unsupported Android Keystore IV.");
        byte[] clear = utf8(password);
        try {
            byte[] encrypted = cipher.doFinal(clear);
            byte[] packed = Arrays.copyOf(iv, iv.length + encrypted.length);
            System.arraycopy(encrypted, 0, packed, iv.length, encrypted.length);
            return packed;
        } finally {
            Arrays.fill(clear, (byte) 0);
        }
    }

    static String decryptPassword(SecretKey key, Profile profile, byte[] packed) throws GeneralSecurityException {
        if (packed.length <= GCM_IV_BYTES + GCM_TAG_BYTES) throw new GeneralSecurityException("Invalid saved password.");
        Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
        cipher.init(Cipher.DECRYPT_MODE, key, new GCMParameterSpec(128, packed, 0, GCM_IV_BYTES));
        cipher.updateAAD(passwordAad(profile));
        byte[] clear = cipher.doFinal(packed, GCM_IV_BYTES, packed.length - GCM_IV_BYTES);
        try {
            return new String(clear, StandardCharsets.UTF_8);
        } finally {
            Arrays.fill(clear, (byte) 0);
        }
    }

    private byte[] deviceSeed(Profile profile, boolean allowNew) throws Exception {
        String slot = "device." + hex(MessageDigest.getInstance("SHA-256")
                .digest(utf8(profile.server() + "\n" + profile.id())));
        String stored = prefs.getString(slot, null);
        SecretKey wrap = wrapKey(androidKeys(), WRAP_KEY, stored == null && allowNew);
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

    private static KeyStore androidKeys() throws GeneralSecurityException, IOException {
        KeyStore keys = KeyStore.getInstance("AndroidKeyStore");
        keys.load(null);
        return keys;
    }

    private static SecretKey wrapKey(KeyStore keys, String alias, boolean create) throws GeneralSecurityException {
        SecretKey wrap = (SecretKey) keys.getKey(alias, null);
        if (wrap != null || !create) return wrap;
        KeyGenerator generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore");
        generator.init(new KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256).build());
        return generator.generateKey();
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
        boolean pinned = !profile.pin().isEmpty();
        boolean literalIp = false;
        try {
            literalIpv4(URI.create(profile.server()).getHost());
            literalIp = true;
        } catch (RuntimeException ignored) { }
        HttpsURLConnection http = (HttpsURLConnection) ((pinned || literalIp)
                ? url.openConnection(Proxy.NO_PROXY) : url.openConnection());
        try {
            if (pinned) {
                SSLContext tls = SSLContext.getInstance("TLS");
                tls.init(null, new TrustManager[]{new PinnedTrust(profile.pin())}, null);
                http.setSSLSocketFactory(tls.getSocketFactory());
                // Leave hostname verification enabled: the certificate must also match this IP.
            } else if (literalIp) {
                // First connection to a typed IP address: accept and remember the
                // certificate for pinning. Hostname verification still requires
                // the certificate to name this exact IP address.
                SSLContext tls = SSLContext.getInstance("TLS");
                tls.init(null, new TrustManager[]{new FirstUseTrust()}, null);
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

    static final class PinnedTrust implements X509TrustManager {
        private final String pin;
        PinnedTrust(String pin) { this.pin = pin; }

        @Override public void checkServerTrusted(X509Certificate[] chain, String authType) throws CertificateException {
            if (chain == null || chain.length == 0) throw new CertificateException("Missing ShopLedger host certificate.");
            chain[0].checkValidity();
            try {
                String actual = hex(MessageDigest.getInstance("SHA-256").digest(chain[0].getEncoded()));
                if (!MessageDigest.isEqual(utf8(pin), utf8(actual))) throw new CertificateException("ShopLedger host certificate does not match the pairing link.");
            } catch (java.security.NoSuchAlgorithmException error) {
                throw new CertificateException(error);
            }
        }

        @Override public void checkClientTrusted(X509Certificate[] chain, String authType) throws CertificateException {
            throw new CertificateException("Client TLS certificates are not used by ShopLedger.");
        }

        @Override public X509Certificate[] getAcceptedIssuers() { return new X509Certificate[0]; }
    }

    static final class FirstUseTrust implements X509TrustManager {
        @Override public void checkServerTrusted(X509Certificate[] chain, String authType) throws CertificateException {
            if (chain == null || chain.length == 0) throw new CertificateException("Missing ShopLedger host certificate.");
            chain[0].checkValidity();
            try {
                FIRST_USE_PIN.set(hex(MessageDigest.getInstance("SHA-256").digest(chain[0].getEncoded())));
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
