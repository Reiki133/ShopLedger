package com.shopledger.remote;

import org.bouncycastle.crypto.params.Ed25519PrivateKeyParameters;
import org.junit.Test;

import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.IOException;

import static org.junit.Assert.assertArrayEquals;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertThrows;

public class RemoteApiTest {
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
        assertEquals("", RemoteApi.parsePairing("https://books.example.com/#shopledger-v1-" + id + secret, "owner").profile().pin());
        assertThrows(IllegalArgumentException.class, () -> RemoteApi.parsePairing(lan.replace("192.168.1.20", "8.8.8.8"), "owner"));
        assertThrows(IllegalArgumentException.class, () -> RemoteApi.parsePairing(lan.replace("https://", "http://"), "owner"));
        assertThrows(IllegalArgumentException.class, () -> RemoteApi.parsePairing(lan.substring(0, lan.length() - 1), "owner"));
    }

    @Test public void enforcesCanonicalHttpsOrigin() {
        assertEquals("https://books.example.com:8443/", RemoteApi.checkOrigin("https://books.example.com:8443/"));
        for (String invalid : new String[]{"http://books.example.com/", "https://books.example.com", "https://books.example.com:443/",
                "https://user@books.example.com/", "https://books.example.com/path", "https://books.example.com/?query", "https://BOOKS.example.com/"}) {
            assertThrows(IllegalArgumentException.class, () -> RemoteApi.checkOrigin(invalid));
        }
    }

    @Test public void proofMessagesMatchTheHostWireFormat() {
        String origin = "https://books.example.com/", id = "0123456789abcdef0123456789abcdef";
        RemoteApi.Profile profile = new RemoteApi.Profile(origin, id, "owner");
        assertEquals("shopledger-login-v1\n" + origin + "\n" + id + "\nchallenge", RemoteApi.loginProof(profile, "challenge"));
        assertEquals("shopledger-enrollment-v1\n" + origin + "\n" + id + "\nsecret\npublic",
                RemoteApi.enrollmentProof(profile, "secret", "public"));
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
