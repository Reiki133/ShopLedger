package com.shopledger.remote;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.view.View;

import org.json.JSONObject;

import java.util.List;

final class ProfitChart extends View {
    private static final int[] COLORS = {0xff24684f, 0xffb85e37, 0xff3d5b86};
    private static final String[] KEYS = {"revenue", "expenses", "net"};
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final List<JSONObject> months;
    private final float density;

    ProfitChart(Context context, List<JSONObject> months) {
        super(context);
        this.months = months;
        density = getResources().getDisplayMetrics().density;
        setContentDescription("Monthly revenue, expenses and net profit graph. Exact figures are in Monthly values.");
    }

    @Override protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        double low = 0, high = 0;
        for (JSONObject month : months) for (String key : KEYS) {
            double amount = month.optLong(key);
            low = Math.min(low, amount);
            high = Math.max(high, amount);
        }
        if (low == high) high = 1;
        float left = 12 * density, top = 34 * density, bottom = getHeight() - 32 * density;
        float step = (getWidth() - 2 * left) / months.size();
        float zero = y(0, low, high, top, bottom);
        paint.setColor(0xffd5ddd7);
        canvas.drawLine(left, zero, getWidth() - left, zero, paint);
        paint.setTextSize(11 * density);
        String[] names = {"Revenue", "Expenses", "Net profit"};
        for (int s = 0; s < names.length; s++) {
            paint.setColor(COLORS[s]);
            canvas.drawText(names[s], left + s * (getWidth() - 2 * left) / 3, 19 * density, paint);
        }
        float bar = step * 0.19f;
        for (int i = 0; i < months.size(); i++) {
            float x = left + (i + 0.5f) * step;
            JSONObject month = months.get(i);
            for (int s = 0; s < KEYS.length; s++) {
                float value = y(month.optLong(KEYS[s]), low, high, top, bottom);
                paint.setColor(COLORS[s]);
                float start = x + (s - 1.5f) * bar;
                canvas.drawRect(start, Math.min(zero, value), start + bar * .85f, Math.max(zero, value), paint);
            }
            String name = month.optString("month");
            if (name.length() == 7 && (i == 0 || i == months.size() - 1 || (i % 2 == 0 && step >= 24 * density))) {
                String label = name.substring(5);
                paint.setColor(0xff465950);
                canvas.drawText(label, x - paint.measureText(label) / 2, bottom + 17 * density, paint);
            }
        }
    }

    private static float y(double value, double low, double high, float top, float bottom) {
        return (float) (bottom - (value - low) / (high - low) * (bottom - top));
    }
}
