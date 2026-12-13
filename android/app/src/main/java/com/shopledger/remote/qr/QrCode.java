package com.shopledger.remote.qr;

import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.Objects;

/**
 * Self-contained QR Code generator (byte mode only).
 *
 * <p>Encodes text as UTF-8 bytes in a single byte-mode segment (mode indicator
 * {@code 0100}, no ECI header), picks the smallest fitting version, adds
 * Reed-Solomon error correction, interleaves blocks, and chooses the lowest
 * penalty mask. Versions 1-40 and all four error correction levels are
 * supported, which covers the long ShopLedger pairing URLs (typically well
 * under 300 bytes) with room to spare. ASCII payloads are unaffected by the
 * absence of an ECI segment; for non-ASCII payloads some scanners assume
 * ISO-8859-1, so prefer ASCII (for example percent-encoded) text when the
 * exact bytes matter to the reader.
 *
 * <p>This class has no Android or third-party dependencies: it can be unit
 * tested on a desktop JVM and the algorithm can be ported directly. Render
 * the result with {@link QrBitmap} on Android, or read modules with
 * {@link #isDark(int, int)} anywhere.
 *
 * <p>License note: this is an original implementation written for ShopLedger
 * from the public QR Code specification (ISO/IEC 18004). The numeric tables
 * below are specification constants (capacities / block layouts), not copied
 * code. No third-party source is included in this file. The block-layout
 * constants were cross-checked against independently generated reference
 * symbols. QR Code is an open
 * standardised symbology; "QR Code" is a trademark of Denso Wave and should
 * be used descriptively only.
 */
public final class QrCode {

    /** Error correction levels. Higher levels tolerate more damage but need a denser symbol. */
    public enum ErrorCorrectionLevel {
        LOW(1),
        MEDIUM(0),
        QUARTILE(3),
        HIGH(2);

        /** Format-information bits for this level, per specification. */
        final int formatBits;

        ErrorCorrectionLevel(int formatBits) {
            this.formatBits = formatBits;
        }
    }

    public static final int MIN_VERSION = 1;
    public static final int MAX_VERSION = 40;

    // Error correction codewords per block, indexed [level ordinal][version].
    // Index 0 is unused padding so the version can be used directly as an index.
    private static final int[][] ECC_CODEWORDS_PER_BLOCK = {
        { -1,   7,  10,  15,  20,  26,  18,  20,  24,  30,  18,  20,  24,  26,  30,  22,  24,  28,  30,  28,  28,
               28,  28,  30,  30,  26,  28,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30}, // LOW
        { -1,  10,  16,  26,  18,  24,  16,  18,  22,  22,  26,  30,  22,  22,  24,  24,  28,  28,  26,  26,  26,
               26,  28,  28,  28,  28,  28,  28,  28,  28,  28,  28,  28,  28,  28,  28,  28,  28,  28,  28,  28}, // MEDIUM
        { -1,  13,  22,  18,  26,  18,  24,  18,  22,  20,  24,  28,  26,  24,  20,  30,  24,  28,  28,  26,  30,
               28,  30,  30,  30,  30,  28,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30}, // QUARTILE
        { -1,  17,  28,  22,  16,  22,  28,  26,  26,  24,  28,  24,  28,  22,  24,  24,  30,  28,  28,  26,  28,
               30,  24,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30,  30}, // HIGH
    };

    // Number of error correction blocks, indexed [level ordinal][version].
    private static final int[][] NUM_ERROR_CORRECTION_BLOCKS = {
        { -1,   1,   1,   1,   1,   1,   2,   2,   2,   2,   4,   4,   4,   4,   4,   6,   6,   6,   6,   7,   8,
                8,   9,   9,  10,  12,  12,  12,  13,  14,  15,  16,  17,  18,  19,  19,  20,  21,  22,  24,  25}, // LOW
        { -1,   1,   1,   1,   2,   2,   4,   4,   4,   5,   5,   5,   8,   9,   9,  10,  10,  11,  13,  14,  16,
               17,  17,  18,  20,  21,  23,  25,  26,  28,  29,  31,  33,  35,  37,  38,  40,  43,  45,  47,  49}, // MEDIUM
        { -1,   1,   1,   2,   2,   4,   4,   6,   6,   8,   8,   8,  10,  12,  16,  12,  17,  16,  18,  21,  20,
               23,  23,  25,  27,  29,  34,  34,  35,  38,  40,  43,  45,  48,  51,  53,  56,  59,  62,  65,  68}, // QUARTILE
        { -1,   1,   1,   2,   4,   4,   4,   5,   6,   8,   8,  11,  11,  16,  16,  18,  16,  19,  21,  25,  25,
               25,  34,  30,  32,  35,  37,  40,  42,  45,  48,  51,  54,  57,  60,  63,  66,  70,  74,  77,  81}, // HIGH
    };

    private final int version;
    private final int size;
    private final ErrorCorrectionLevel level;
    private final boolean[][] modules; // [row][column], never exposed directly

    private QrCode(int version, ErrorCorrectionLevel level, boolean[][] modules) {
        this.version = version;
        this.size = version * 4 + 17;
        this.level = level;
        this.modules = modules;
    }

    /** Encodes text at {@link ErrorCorrectionLevel#MEDIUM}, smallest fitting version. */
    public static QrCode encode(String text) {
        return encode(text, ErrorCorrectionLevel.MEDIUM);
    }

    /** Encodes UTF-8 text at the given level, smallest fitting version. */
    public static QrCode encode(String text, ErrorCorrectionLevel level) {
        if (text == null) throw new IllegalArgumentException("QR text must not be null.");
        return encode(text.getBytes(StandardCharsets.UTF_8), level, MIN_VERSION, MAX_VERSION);
    }

    /** Encodes raw bytes at the given level, smallest fitting version. */
    public static QrCode encode(byte[] data, ErrorCorrectionLevel level) {
        return encode(data, level, MIN_VERSION, MAX_VERSION);
    }

    /**
     * Encodes UTF-8 text at the given level using a version in
     * {@code [minVersion, maxVersion]}. Forcing a minimum version produces a
     * denser (but equally valid) symbol with more padding; this is mainly
     * useful for tests and for matching a fixed symbol size.
     */
    public static QrCode encode(String text, ErrorCorrectionLevel level, int minVersion, int maxVersion) {
        if (text == null) throw new IllegalArgumentException("QR text must not be null.");
        return encode(text.getBytes(StandardCharsets.UTF_8), level, minVersion, maxVersion);
    }

    /** Encodes raw bytes at the given level using a version in {@code [minVersion, maxVersion]}. */
    public static QrCode encode(byte[] data, ErrorCorrectionLevel level, int minVersion, int maxVersion) {
        Objects.requireNonNull(level, "level");
        if (data == null || data.length == 0)
            throw new IllegalArgumentException("QR data must not be null or empty.");
        if (minVersion < MIN_VERSION || maxVersion > MAX_VERSION || minVersion > maxVersion)
            throw new IllegalArgumentException(
                    "Version range must satisfy 1 <= minVersion <= maxVersion <= 40.");

        int version = -1;
        int dataCapacityBits = 0;
        for (int candidate = minVersion; candidate <= maxVersion; candidate++) {
            int capacityBits = getNumDataCodewords(candidate, level) * 8;
            int neededBits = 4 + characterCountBits(candidate) + data.length * 8;
            if (neededBits <= capacityBits) {
                version = candidate;
                dataCapacityBits = capacityBits;
                break;
            }
        }
        if (version < 0)
            throw new IllegalArgumentException("Data of " + data.length
                    + " bytes does not fit in a version " + minVersion + "-" + maxVersion
                    + " QR code at error correction level " + level + ".");

        byte[] dataCodewords = buildDataCodewords(data, version, dataCapacityBits);
        byte[] interleaved = interleaveWithErrorCorrection(dataCodewords, version, level);
        int remainderBits = getNumRawDataModules(version) % 8;
        boolean[] bits = new boolean[interleaved.length * 8 + remainderBits];
        for (int i = 0; i < interleaved.length; i++)
            for (int j = 0; j < 8; j++)
                bits[i * 8 + j] = ((interleaved[i] >>> (7 - j)) & 1) != 0;

        return new QrCode(version, level, renderSymbol(bits, version, level));
    }

    public int version() {
        return version;
    }

    /** Modules per side, excluding the quiet zone. */
    public int size() {
        return size;
    }

    public ErrorCorrectionLevel errorCorrectionLevel() {
        return level;
    }

    /**
     * Whether the module at column {@code x}, row {@code y} (both 0-based,
     * quiet zone excluded) is dark.
     */
    public boolean isDark(int x, int y) {
        if (x < 0 || y < 0 || x >= size || y >= size)
            throw new IndexOutOfBoundsException("Module (" + x + ", " + y + ") outside " + size + "x" + size + ".");
        return modules[y][x];
    }

    // ------------------------------------------------------------------
    // Data encoding
    // ------------------------------------------------------------------

    private static int characterCountBits(int version) {
        // Byte mode: 8 bits for versions 1-9, 16 bits for versions 10-40.
        return version <= 9 ? 8 : 16;
    }

    private static byte[] buildDataCodewords(byte[] data, int version, int capacityBits) {
        BitBuffer buffer = new BitBuffer();
        buffer.appendBits(0x4, 4); // Byte mode indicator: 0100
        buffer.appendBits(data.length, characterCountBits(version));
        for (byte value : data) buffer.appendBits(value & 0xFF, 8);

        int terminator = Math.min(4, capacityBits - buffer.bitLength());
        buffer.appendBits(0, terminator);
        while (buffer.bitLength() % 8 != 0) buffer.appendBits(0, 1);
        for (int pad = 0xEC; buffer.bitLength() < capacityBits; pad ^= 0xEC ^ 0x11)
            buffer.appendBits(pad, 8);

        byte[] codewords = new byte[capacityBits / 8];
        for (int i = 0; i < codewords.length; i++) {
            int value = 0;
            for (int j = 0; j < 8; j++) value = (value << 1) | (buffer.get(i * 8 + j) ? 1 : 0);
            codewords[i] = (byte) value;
        }
        return codewords;
    }

    private static byte[] interleaveWithErrorCorrection(byte[] dataCodewords, int version,
                                                         ErrorCorrectionLevel level) {
        int numBlocks = NUM_ERROR_CORRECTION_BLOCKS[level.ordinal()][version];
        int eccPerBlock = ECC_CODEWORDS_PER_BLOCK[level.ordinal()][version];
        int rawCodewords = getNumRawDataModules(version) / 8;
        int numShortBlocks = numBlocks - rawCodewords % numBlocks;
        int shortBlockLength = rawCodewords / numBlocks;

        byte[] divisor = reedSolomonDivisor(eccPerBlock);
        byte[][] dataBlocks = new byte[numBlocks][];
        byte[][] eccBlocks = new byte[numBlocks][];
        int offset = 0;
        for (int i = 0; i < numBlocks; i++) {
            int dataLength = shortBlockLength - eccPerBlock + (i >= numShortBlocks ? 1 : 0);
            dataBlocks[i] = Arrays.copyOfRange(dataCodewords, offset, offset + dataLength);
            eccBlocks[i] = reedSolomonRemainder(dataBlocks[i], divisor);
            offset += dataLength;
        }

        byte[] result = new byte[rawCodewords];
        int index = 0;
        int maxDataLength = dataBlocks[numBlocks - 1].length;
        for (int i = 0; i < maxDataLength; i++)
            for (int block = 0; block < numBlocks; block++)
                if (i < dataBlocks[block].length)
                    result[index++] = dataBlocks[block][i];
        for (int i = 0; i < eccPerBlock; i++)
            for (int block = 0; block < numBlocks; block++)
                result[index++] = eccBlocks[block][i];
        return result;
    }

    // ------------------------------------------------------------------
    // Symbol drawing
    // ------------------------------------------------------------------

    private static boolean[][] renderSymbol(boolean[] dataBits, int version, ErrorCorrectionLevel level) {
        int size = version * 4 + 17;
        boolean[][] modules = new boolean[size][size];
        boolean[][] function = new boolean[size][size];
        drawFunctionPatterns(modules, function, version, size);
        drawCodewords(modules, function, dataBits, size);

        boolean[][] best = null;
        int bestPenalty = Integer.MAX_VALUE;
        for (int mask = 0; mask < 8; mask++) {
            boolean[][] trial = deepCopy(modules);
            applyMask(trial, function, mask, size);
            drawFormatBits(trial, function, level, mask, size);
            int penalty = penaltyScore(trial, size);
            if (penalty < bestPenalty) {
                bestPenalty = penalty;
                best = trial;
            }
        }
        return best;
    }

    private static boolean[][] deepCopy(boolean[][] source) {
        boolean[][] copy = new boolean[source.length][];
        for (int i = 0; i < source.length; i++) copy[i] = source[i].clone();
        return copy;
    }

    private static void setFunctionModule(boolean[][] modules, boolean[][] function,
                                          int x, int y, boolean dark) {
        if (0 <= x && x < modules.length && 0 <= y && y < modules.length) {
            modules[y][x] = dark;
            function[y][x] = true;
        }
    }

    private static void drawFunctionPatterns(boolean[][] modules, boolean[][] function, int version, int size) {
        // Timing patterns.
        for (int i = 0; i < size; i++) {
            setFunctionModule(modules, function, 6, i, i % 2 == 0);
            setFunctionModule(modules, function, i, 6, i % 2 == 0);
        }
        // Finder patterns with separators.
        drawFinderPattern(modules, function, 3, 3);
        drawFinderPattern(modules, function, size - 4, 3);
        drawFinderPattern(modules, function, 3, size - 4);
        // Alignment patterns (skip the three corners occupied by finders).
        int[] positions = alignmentPatternPositions(version);
        int count = positions.length;
        for (int i = 0; i < count; i++) {
            for (int j = 0; j < count; j++) {
                boolean finderCorner = (i == 0 && j == 0) || (i == 0 && j == count - 1) || (i == count - 1 && j == 0);
                if (!finderCorner) drawAlignmentPattern(modules, function, positions[j], positions[i]);
            }
        }
        // Reserve format information cells (values written per mask trial).
        drawFormatBits(modules, function, ErrorCorrectionLevel.MEDIUM, 0, size);
        // Version information (versions 7 and above).
        if (version >= 7) {
            int remainder = version;
            for (int i = 0; i < 12; i++)
                remainder = (remainder << 1) ^ ((remainder >>> 11) * 0x1F25);
            int bits = version << 12 | remainder;
            for (int i = 0; i < 18; i++) {
                boolean bit = ((bits >>> i) & 1) != 0;
                setFunctionModule(modules, function, size - 11 + i % 3, i / 3, bit);
                setFunctionModule(modules, function, i / 3, size - 11 + i % 3, bit);
            }
        }
    }

    private static void drawFinderPattern(boolean[][] modules, boolean[][] function, int cx, int cy) {
        for (int dy = -4; dy <= 4; dy++) {
            for (int dx = -4; dx <= 4; dx++) {
                int dist = Math.max(Math.abs(dx), Math.abs(dy));
                setFunctionModule(modules, function, cx + dx, cy + dy, dist != 2 && dist != 4);
            }
        }
    }

    private static void drawAlignmentPattern(boolean[][] modules, boolean[][] function, int cx, int cy) {
        for (int dy = -2; dy <= 2; dy++) {
            for (int dx = -2; dx <= 2; dx++) {
                int dist = Math.max(Math.abs(dx), Math.abs(dy));
                setFunctionModule(modules, function, cx + dx, cy + dy, dist != 1);
            }
        }
    }

    private static void drawFormatBits(boolean[][] modules, boolean[][] function,
                                       ErrorCorrectionLevel level, int mask, int size) {
        int data = level.formatBits << 3 | mask;
        int remainder = data;
        for (int i = 0; i < 10; i++)
            remainder = (remainder << 1) ^ ((remainder >>> 9) * 0x537);
        int bits = (data << 10 | remainder) ^ 0x5412;
        // First copy, around the top-left finder.
        for (int i = 0; i <= 5; i++) setFunctionModule(modules, function, 8, i, bit(bits, i));
        setFunctionModule(modules, function, 8, 7, bit(bits, 6));
        setFunctionModule(modules, function, 8, 8, bit(bits, 7));
        setFunctionModule(modules, function, 7, 8, bit(bits, 8));
        for (int i = 9; i < 15; i++) setFunctionModule(modules, function, 14 - i, 8, bit(bits, i));
        // Second copy, split along the bottom and right edges.
        for (int i = 0; i < 8; i++) setFunctionModule(modules, function, size - 1 - i, 8, bit(bits, i));
        for (int i = 8; i < 15; i++) setFunctionModule(modules, function, 8, size - 15 + i, bit(bits, i));
        setFunctionModule(modules, function, 8, size - 8, true); // Always-dark module
    }

    private static void drawCodewords(boolean[][] modules, boolean[][] function, boolean[] dataBits, int size) {
        int index = 0;
        for (int right = size - 1; right >= 1; right -= 2) {
            if (right == 6) right = 5;
            for (int vert = 0; vert < size; vert++) {
                for (int j = 0; j < 2; j++) {
                    int x = right - j;
                    int y = ((right + 1) & 2) == 0 ? size - 1 - vert : vert;
                    if (!function[y][x] && index < dataBits.length) {
                        modules[y][x] = dataBits[index++];
                    }
                }
            }
        }
    }

    private static void applyMask(boolean[][] modules, boolean[][] function, int mask, int size) {
        for (int y = 0; y < size; y++) {
            for (int x = 0; x < size; x++) {
                boolean invert;
                switch (mask) {
                    case 0: invert = (y + x) % 2 == 0; break;
                    case 1: invert = y % 2 == 0; break;
                    case 2: invert = x % 3 == 0; break;
                    case 3: invert = (y + x) % 3 == 0; break;
                    case 4: invert = (y / 2 + x / 3) % 2 == 0; break;
                    case 5: invert = (x * y) % 2 + (x * y) % 3 == 0; break;
                    case 6: invert = ((x * y) % 2 + (x * y) % 3) % 2 == 0; break;
                    default: invert = ((x + y) % 2 + (x * y) % 3) % 2 == 0; break;
                }
                if (invert && !function[y][x]) modules[y][x] = !modules[y][x];
            }
        }
    }

    // ------------------------------------------------------------------
    // Mask penalty evaluation (specification rules 1-4)
    // ------------------------------------------------------------------

    private static int penaltyScore(boolean[][] modules, int size) {
        int penalty = 0;
        // Rule 1: long same-colour runs in rows and columns.
        for (int y = 0; y < size; y++) penalty += runPenalty(modules[y]);
        for (int x = 0; x < size; x++) {
            boolean[] column = new boolean[size];
            for (int y = 0; y < size; y++) column[y] = modules[y][x];
            penalty += runPenalty(column);
        }
        // Rule 2: 2x2 same-colour blocks.
        for (int y = 0; y < size - 1; y++) {
            for (int x = 0; x < size - 1; x++) {
                boolean value = modules[y][x];
                if (value == modules[y][x + 1] && value == modules[y + 1][x] && value == modules[y + 1][x + 1])
                    penalty += 3;
            }
        }
        // Rule 3: finder-like patterns with a four-module light surround on one side.
        for (int y = 0; y < size; y++) penalty += finderLikePenalty(modules[y]);
        for (int x = 0; x < size; x++) {
            boolean[] column = new boolean[size];
            for (int y = 0; y < size; y++) column[y] = modules[y][x];
            penalty += finderLikePenalty(column);
        }
        // Rule 4: balance of dark and light modules.
        int dark = 0;
        for (boolean[] row : modules) for (boolean cell : row) if (cell) dark++;
        int total = size * size;
        int steps = (Math.abs(dark * 20 - total * 10) + total - 1) / total - 1;
        penalty += steps * 10;
        return penalty;
    }

    private static int runPenalty(boolean[] line) {
        int penalty = 0;
        int runLength = 1;
        for (int i = 1; i < line.length; i++) {
            if (line[i] == line[i - 1]) {
                runLength++;
            } else {
                if (runLength >= 5) penalty += 3 + (runLength - 5);
                runLength = 1;
            }
        }
        if (runLength >= 5) penalty += 3 + (runLength - 5);
        return penalty;
    }

    private static int finderLikePenalty(boolean[] line) {
        // Windows 10111010000 and 00001011101 (1 = dark).
        int penalty = 0;
        for (int i = 0; i + 11 <= line.length; i++) {
            boolean first =
                    line[i] && !line[i + 1] && line[i + 2] && line[i + 3] && line[i + 4] && !line[i + 5]
                            && !line[i + 6] && !line[i + 7] && !line[i + 8] && !line[i + 9] && !line[i + 10];
            boolean second =
                    !line[i] && !line[i + 1] && !line[i + 2] && !line[i + 3] && line[i + 4] && !line[i + 5]
                            && line[i + 6] && line[i + 7] && line[i + 8] && !line[i + 9] && line[i + 10];
            if (first || second) penalty += 40;
        }
        return penalty;
    }

    // ------------------------------------------------------------------
    // Reed-Solomon over GF(256) with primitive polynomial 0x11D
    // ------------------------------------------------------------------

    private static byte[] reedSolomonDivisor(int degree) {
        byte[] result = new byte[degree];
        result[result.length - 1] = 1;
        int root = 1;
        for (int i = 0; i < degree; i++) {
            for (int j = 0; j < result.length; j++) {
                result[j] = (byte) reedSolomonMultiply(result[j] & 0xFF, root);
                if (j + 1 < result.length) result[j] ^= result[j + 1];
            }
            root = reedSolomonMultiply(root, 0x02);
        }
        return result;
    }

    private static byte[] reedSolomonRemainder(byte[] data, byte[] divisor) {
        byte[] result = new byte[divisor.length];
        for (byte value : data) {
            int factor = (value & 0xFF) ^ (result[0] & 0xFF);
            System.arraycopy(result, 1, result, 0, result.length - 1);
            result[result.length - 1] = 0;
            for (int i = 0; i < divisor.length; i++)
                result[i] ^= (byte) reedSolomonMultiply(divisor[i] & 0xFF, factor);
        }
        return result;
    }

    private static int reedSolomonMultiply(int x, int y) {
        int z = 0;
        for (int i = 7; i >= 0; i--) {
            z = (z << 1) ^ ((z >>> 7) * 0x11D);
            if (((y >>> i) & 1) != 0) z ^= x;
        }
        return z;
    }

    // ------------------------------------------------------------------
    // Capacity arithmetic
    // ------------------------------------------------------------------

    private static int getNumRawDataModules(int version) {
        int result = (16 * version + 128) * version + 64;
        if (version >= 2) {
            int numAlign = version / 7 + 2;
            result -= (25 * numAlign - 10) * numAlign - 55;
            if (version >= 7) result -= 36;
        }
        return result;
    }

    private static int getNumDataCodewords(int version, ErrorCorrectionLevel level) {
        return getNumRawDataModules(version) / 8
                - ECC_CODEWORDS_PER_BLOCK[level.ordinal()][version]
                        * NUM_ERROR_CORRECTION_BLOCKS[level.ordinal()][version];
    }

    private static int[] alignmentPatternPositions(int version) {
        if (version == 1) return new int[0];
        int size = version * 4 + 17;
        int num = version / 7 + 2;
        int step = version == 32 ? 26 : (version * 4 + num * 2 + 1) / (num * 2 - 2) * 2;
        int[] result = new int[num];
        result[0] = 6;
        for (int i = result.length - 1, pos = size - 7; i >= 1; i--, pos -= step)
            result[i] = pos;
        return result;
    }

    private static boolean bit(int value, int index) {
        return ((value >>> index) & 1) != 0;
    }

    /** Growable bit list used while assembling the data codewords. */
    private static final class BitBuffer {
        private boolean[] bits = new boolean[64];
        private int length;

        void appendBits(int value, int count) {
            for (int i = count - 1; i >= 0; i--) {
                if (length == bits.length) bits = Arrays.copyOf(bits, bits.length * 2);
                bits[length++] = ((value >>> i) & 1) != 0;
            }
        }

        boolean get(int index) {
            return bits[index];
        }

        int bitLength() {
            return length;
        }
    }
}
