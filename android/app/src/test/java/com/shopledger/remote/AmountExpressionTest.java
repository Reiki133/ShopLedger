package com.shopledger.remote;

import org.junit.Test;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertThrows;

public class AmountExpressionTest {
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
