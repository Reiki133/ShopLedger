package com.shopledger.remote;

import org.bouncycastle.crypto.params.Ed25519PrivateKeyParameters;
import org.junit.Test;

import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.security.GeneralSecurityException;
import java.util.Arrays;

import javax.crypto.spec.SecretKeySpec;

import static org.junit.Assert.assertArrayEquals;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertThrows;
import static org.junit.Assert.assertTrue;

public class RemoteApiTest {
    private static final String ID = "0123456789abcdef0123456789abcdef";
    private static final String SECRET = ID + ID;
    private static final String PIN = SECRET.replace('0', '1');
    private static final String DIRECT = "#shopledger-direct-v1-" + ID + SECRET + "-" + PIN;

    @Test public void parsesLanAndProxyPairingLinks() {
        String id = "0123456789abcdef0123456789abcdef";
        String secret = id + id;
        String pin = secret.replace('0', '1');
        String lan = "https://192.168.1.20:8765/#shopledger-lan-v1-" + id + secret + "-" + pin;
        RemoteApi.Pairing pairing = RemoteApi.parsePairing(" " + lan + "\n", "owner");
        assertEquals("https://192.168.1.20:8765/", pairing.profile().server());
        assertEquals(id, pairing.profile().id());
        assertEquals(pin, pairing.profile().pin());
        assertEquals(secret, pairing.secret());
        assertEquals("https://100.64.20.5:8765/", RemoteApi.parsePairing(lan.replace("192.168.1.20", "100.64.20.5"), "owner").profile().server());
        assertEquals("", RemoteApi.parsePairing("https://books.example.com/#shopledger-v1-" + id + secret, "owner").profile().pin());
        assertThrows(IllegalArgumentException.class, () -> RemoteApi.parsePairing(lan.replace("192.168.1.20", "8.8.8.8"), "owner"));
        assertThrows(IllegalArgumentException.class, () -> RemoteApi.parsePairing(lan.replace("https://", "http://"), "owner"));
        assertThrows(IllegalArgumentException.class, () -> RemoteApi.parsePairing(lan.substring(0, lan.length() - 1), "owner"));
    }

    @Test public void parsesQrPayloadSecretKeyAndTypedAddress() {
        String qr = "shopledger-pair-v1|lan|192.168.1.20|8765|" + ID + "|" + SECRET + "|" + PIN;
        RemoteApi.Pairing pairing = RemoteApi.parsePairing(" " + qr + "\n", "owner");
        assertEquals("https://192.168.1.20:8765/", pairing.profile().server());
        assertEquals(ID, pairing.profile().id());
        assertEquals(PIN, pairing.profile().pin());
        assertEquals(SECRET, pairing.secret());
        assertThrows(IllegalArgumentException.class,
                () -> RemoteApi.parsePairing(qr.replace("|lan|", "|direct|"), "owner"));
        assertThrows(IllegalArgumentException.class,
                () -> RemoteApi.parsePairing(qr.replace("8765", "70000"), "owner"));

        RemoteApi.PairingFields fields = RemoteApi.pairingFields(qr);
        assertEquals("192.168.1.20", fields.ip());
        assertEquals("8765", fields.port());
        assertEquals(SECRET, fields.secret());

        String secretKey = ID + "-" + SECRET;
        assertEquals(new RemoteApi.PairingFields("", "", SECRET), RemoteApi.pairingFields(secretKey));
        RemoteApi.Pairing manual = RemoteApi.pairingFor("192.168.1.20", "8765", secretKey, "owner");
        assertEquals("https://192.168.1.20:8765/", manual.profile().server());
        assertEquals("", manual.profile().pin());
        assertEquals(SECRET, manual.secret());
        assertEquals("https://8.8.4.4:10443/",
                RemoteApi.pairingFor("8.8.4.4", "10443", ID + SECRET, "owner").profile().server());
        assertThrows(IllegalArgumentException.class,
                () -> RemoteApi.pairingFor("999.1.1.1", "8765", secretKey, "owner"));
        assertThrows(IllegalArgumentException.class,
                () -> RemoteApi.pairingFor("192.168.1.20", "0", secretKey, "owner"));
        assertThrows(IllegalArgumentException.class,
                () -> RemoteApi.pairingFor("192.168.1.20", "8765", "not-a-secret", "owner"));
    }

    @Test public void enforcesCanonicalHttpsOrigin() {
        assertEquals("https://books.example.com:8443/", RemoteApi.checkOrigin("https://books.example.com:8443/"));
        for (String invalid : new String[]{"http://books.example.com/", "https://books.example.com", "https://books.example.com:443/",
                "https://user@books.example.com/", "https://books.example.com/path", "https://books.example.com/?query", "https://BOOKS.example.com/"}) {
            assertThrows(IllegalArgumentException.class, () -> RemoteApi.checkOrigin(invalid));
        }
    }

    @Test public void parsesPublicDirectPairingAndKeepsTheCanonicalProofOrigin() {
        String server = "https://8.8.4.4:10443/";
        RemoteApi.Pairing pairing = RemoteApi.parsePairing(" " + server + DIRECT + "\n", "owner");
        assertEquals(new RemoteApi.Profile(server, ID, "owner", PIN), pairing.profile());
        assertEquals(SECRET, pairing.secret());
        assertEquals("shopledger-enrollment-v1\n" + server + "\n" + ID + "\n" + SECRET + "\nkey",
                RemoteApi.enrollmentProof(pairing.profile(), SECRET, "key"));
        // The host canonicalizes HTTPS on port 443 by omitting the port.
        assertEquals("https://8.8.4.4/", RemoteApi.parsePairing("https://8.8.4.4/" + DIRECT, "owner").profile().server());
    }

    @Test public void directPairingRejectsNonPublicOrNonLiteralAddresses() {
        for (String host : new String[]{"books.example.com", "[2606:4700:4700::1111]", "8.8.4", "8.008.4.4",
                "0x08080404", "8.8.4.256", "8.8.4.4.", "0.1.2.3", "127.0.0.1", "169.254.1.1",
                "10.0.0.7", "172.31.0.7", "192.168.1.7", "100.64.0.7", "192.0.2.7", "198.18.0.7",
                "224.0.0.1", "240.0.0.1", "255.255.255.255"}) {
            assertThrows(host, IllegalArgumentException.class,
                    () -> RemoteApi.parsePairing("https://" + host + ":10443/" + DIRECT, "owner"));
        }
    }

    @Test public void directPairingRejectsMalformedOriginsAndPayloads() {
        for (String server : new String[]{"http://8.8.4.4:10443/", "https://user@8.8.4.4:10443/",
                "https://8.8.4.4:10443/path", "https://8.8.4.4:10443/?q=1", "https://8.8.4.4:10443",
                "https://8.8.4.4:0/", "https://8.8.4.4:65536/"}) {
            assertThrows(server, IllegalArgumentException.class, () -> RemoteApi.parsePairing(server + DIRECT, "owner"));
        }
        for (String fragment : new String[]{DIRECT.substring(0, DIRECT.length() - 1), DIRECT + "a",
                DIRECT.replace(PIN, PIN.replace('a', 'A')), DIRECT.replace(SECRET, SECRET.substring(1)),
                DIRECT.replace("-" + PIN, PIN), DIRECT.replace("direct-v1", "direct-v2")}) {
            assertThrows(IllegalArgumentException.class,
                    () -> RemoteApi.parsePairing("https://8.8.4.4:10443/" + fragment, "owner"));
        }
    }

    @Test public void savedPinnedProfilesNeedOnlyTheirPinAndLiteralIpv4Origin() {
        for (String host : new String[]{"192.168.1.20", "10.10.10.10", "172.31.1.20", "100.127.1.20", "8.8.4.4"}) {
            String server = "https://" + host + ":10443/";
            assertEquals(PIN, new RemoteApi.Profile(server, ID, "owner", PIN).pin());
        }
        for (String host : new String[]{"books.example.com", "[::ffff:8.8.4.4]", "192.168.1.020", "192.168.1.256"}) {
            assertThrows(host, IllegalArgumentException.class, () -> new RemoteApi.Profile("https://" + host + "/", ID, "owner", PIN));
        }
    }

    @Test public void proofMessagesMatchTheHostWireFormat() {
        String origin = "https://books.example.com/", id = "0123456789abcdef0123456789abcdef";
        RemoteApi.Profile profile = new RemoteApi.Profile(origin, id, "owner");
        assertEquals("shopledger-login-v1\n" + origin + "\n" + id + "\nchallenge", RemoteApi.loginProof(profile, "challenge"));
        assertEquals("shopledger-enrollment-v1\n" + origin + "\n" + id + "\nsecret\npublic",
                RemoteApi.enrollmentProof(profile, "secret", "public"));
    }

    @Test public void savedPasswordRequiresExistingPairingAndExactUsername() {
        var saved = new RemoteApi.Profile("https://books.example.com/", ID, "owner");
        assertTrue(RemoteApi.canUseSavedPassword(saved, " ", "owner", true));
        assertFalse(RemoteApi.canUseSavedPassword(saved, "", "owner", false));
        assertFalse(RemoteApi.canUseSavedPassword(saved, "", "Owner", true));
        assertFalse(RemoteApi.canUseSavedPassword(saved, "new pairing link", "owner", true));
        assertFalse(RemoteApi.canUseSavedPassword(null, "", "owner", true));
    }

    @Test public void rememberedPasswordIsAuthenticatedAndBoundToTheWholeProfile() throws Exception {
        var key = new SecretKeySpec(new byte[32], "AES");
        String server = "https://192.168.1.20:8765/";
        var saved = new RemoteApi.Profile(server, ID, "owner", PIN);
        String password = "  password-\u00e9  ";
        byte[] packed = RemoteApi.encryptPassword(key, saved, password);
        assertEquals(password, RemoteApi.decryptPassword(key, saved, packed));
        assertFalse(Arrays.equals(packed, RemoteApi.encryptPassword(key, saved, password)));
        for (var other : new RemoteApi.Profile[]{
                new RemoteApi.Profile("https://192.168.1.21:8765/", ID, "owner", PIN),
                new RemoteApi.Profile(server, ID.replace('0', '1'), "owner", PIN),
                new RemoteApi.Profile(server, ID, "employee", PIN),
                new RemoteApi.Profile(server, ID, "owner", PIN.replace('1', '2'))}) {
            assertThrows(GeneralSecurityException.class, () -> RemoteApi.decryptPassword(key, other, packed));
        }
        packed[packed.length - 1] ^= 1;
        assertThrows(GeneralSecurityException.class, () -> RemoteApi.decryptPassword(key, saved, packed));
        assertThrows(GeneralSecurityException.class, () -> RemoteApi.decryptPassword(key, saved, new byte[12]));
    }

    @Test public void ed25519MatchesRfc8032Vector() {
        byte[] seed = java.util.HexFormat.of().parseHex("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60");
        Ed25519PrivateKeyParameters key = new Ed25519PrivateKeyParameters(seed, 0);
        assertEquals("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
                RemoteApi.hex(key.generatePublicKey().getEncoded()));
        assertEquals("e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155"
                + "5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b", RemoteApi.sign(key, ""));
    }

    @Test public void boundedTransfersRejectOversizedBodies() throws IOException {
        byte[] input = {1, 2, 3};
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        RemoteApi.copyBounded(new ByteArrayInputStream(input), out, input.length);
        assertArrayEquals(input, out.toByteArray());
        assertThrows(IOException.class, () -> RemoteApi.copyBounded(new ByteArrayInputStream(input), new ByteArrayOutputStream(), 2));
    }
}
