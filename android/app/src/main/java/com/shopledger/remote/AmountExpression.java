package com.shopledger.remote;

import java.math.BigDecimal;
import java.math.MathContext;
import java.math.RoundingMode;

final class AmountExpression {
    private static final MathContext PRECISION = MathContext.DECIMAL128;
    private final String text;
    private int index;

    private AmountExpression(String text) { this.text = text; }

    static long cents(String input) {
        String text = input.trim().replace("$", "").replace(",", "");
        if (text.length() > 256) throw new IllegalArgumentException();
        AmountExpression parser = new AmountExpression(text);
        BigDecimal result = parser.sum(0);
        parser.skipSpaces();
        if (parser.index != text.length()) throw new IllegalArgumentException();
        BigDecimal magnitude = result.abs();
        if (magnitude.compareTo(new BigDecimal("0.005")) < 0) return 0;
        if (magnitude.compareTo(new BigDecimal("1000000000.005")) >= 0) throw new IllegalArgumentException();
        return result.movePointRight(2).setScale(0, RoundingMode.HALF_UP).longValueExact();
    }

    private BigDecimal sum(int depth) {
        BigDecimal value = product(depth);
        while (true) {
            if (take('+')) value = value.add(product(depth), PRECISION);
            else if (take('-')) value = value.subtract(product(depth), PRECISION);
            else return value;
        }
    }

    private BigDecimal product(int depth) {
        BigDecimal value = term(depth);
        while (true) {
            if (take('*') || take('x') || take('X') || take('\u00d7')) value = value.multiply(term(depth), PRECISION);
            else if (take('/')) value = value.divide(term(depth), PRECISION);
            else return value;
        }
    }

    private BigDecimal term(int depth) {
        if (depth >= 32) throw new IllegalArgumentException();
        if (take('+')) return term(depth + 1);
        if (take('-')) return term(depth + 1).negate();
        BigDecimal base = atom(depth);
        if (!take('^')) return base;
        // A signed term on the right makes powers right-associative and allows negative powers.
        BigDecimal power = term(depth + 1);
        if (power.abs().compareTo(BigDecimal.valueOf(999)) > 0 || power.stripTrailingZeros().scale() > 0) {
            throw new IllegalArgumentException("Expected a whole-number exponent from -999 to 999.");
        }
        return base.pow(power.intValueExact(), PRECISION);
    }

    private BigDecimal atom(int depth) {
        if (take('(')) {
            BigDecimal value = sum(depth + 1);
            if (!take(')')) throw new IllegalArgumentException();
            return value;
        }
        int start = index;
        while (index < text.length() && "0123456789.".indexOf(text.charAt(index)) >= 0) index++;
        return new BigDecimal(text.substring(start, index));
    }

    private boolean take(char expected) {
        skipSpaces();
        if (index == text.length() || text.charAt(index) != expected) return false;
        index++;
        return true;
    }

    private void skipSpaces() {
        while (index < text.length() && Character.isWhitespace(text.charAt(index))) index++;
    }
}
