package com.shopledger.remote;

import org.junit.Test;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertThrows;

public class AmountExpressionTest {
    @Test public void evaluatesPowersWithStandardPrecedence() {
        assertEquals(3800L, AmountExpression.cents("2 + 3^2 * 4"));
        assertEquals(51200L, AmountExpression.cents("2^3^2"));
        assertEquals(-400L, AmountExpression.cents("-2^2"));
        assertEquals(400L, AmountExpression.cents("(-2)^2"));
        assertEquals(25L, AmountExpression.cents("2^-2"));
        assertEquals(225L, AmountExpression.cents("1.5^(1+1)"));
        assertThrows(IllegalArgumentException.class, () -> AmountExpression.cents("4^0.5"));
        assertThrows(IllegalArgumentException.class, () -> AmountExpression.cents("2^1000"));
        assertThrows(IllegalArgumentException.class, () -> AmountExpression.cents("10^999"));
        assertThrows(ArithmeticException.class, () -> AmountExpression.cents("0^-1"));
    }

    @Test public void evaluatesPrecedenceAndRoundsToCents() {
        assertEquals(9350L, AmountExpression.cents("2 * $45.50 + 2.50"));
        assertEquals(333L, AmountExpression.cents("(8+2)/3"));
        assertEquals(-113L, AmountExpression.cents("-9/8"));
    }

    @Test public void rejectsInvalidAndOutOfRangeAmounts() {
        assertThrows(ArithmeticException.class, () -> AmountExpression.cents("10/0"));
        assertThrows(IllegalArgumentException.class, () -> AmountExpression.cents("(1+2"));
        assertThrows(IllegalArgumentException.class, () -> AmountExpression.cents("1000000000*2"));
    }
}
