package com.shopledger.remote;

import android.widget.EditText;

import org.json.JSONObject;

import static com.shopledger.remote.MainActivity.obj;
import static com.shopledger.remote.MainActivity.rows;

final class Workspaces {
    private final MainActivity host;

    Workspaces(MainActivity host) { this.host = host; }

    void show() {
        host.screen("Business workspaces", host::home);
        host.heading("Work and sales");
        link("Overview", "dashboard");
        link("Daily operations", "operations");
        link("Employees", "employees");
        link("Customers and vehicles", "customers");
        link("Vehicle directory", "vehicles");
        link("Items and packages", "items");
        host.heading("Purchases and accounting");
        link("Suppliers", "suppliers");
        link("Recurring bills", "recurring-bills");
        link("Banking", "banking");
        link("Journals and ledger", "journals");
        link("General ledger splits", "ledger");
        link("Chart of accounts", "accounts");
        link("Reports", "reports");
        link("Business settings", "business-settings");
    }

    private void link(String label, String kind) {
        host.button(label, () -> open(kind, this::show));
    }

    void open(String kind, Runnable back) {
        load(kind, "", 0, back);
    }

    private void load(String kind, String query, int offset, Runnable back) {
        if (!kind.matches("[a-z0-9-]{1,128}") || offset < 0 || offset > 1_000_000 || offset % 25 != 0) {
            throw new IllegalArgumentException("Invalid workspace link.");
        }
        host.post("/v1/company/workspaces/" + kind, obj("query", query, "offset", offset),
                view -> render(kind, query, offset, back, view));
    }

    private void render(String kind, String query, int offset, Runnable back, JSONObject view) {
        host.screen(view.optString("title", "Workspace"), back);
        if (!view.optString("subtitle", "").isEmpty()) host.text(view.optString("subtitle"));
        host.text("Read-only view");
        EditText filter = host.field("Filter workspace", query);
        host.button("Apply filter", () -> {
            String term = MainActivity.value(filter).trim();
            if (RemoteApi.utf8(term).length > 160) throw new IllegalArgumentException("Use a shorter search term.");
            load(kind, term, 0, back);
        });
        if (!query.isEmpty()) host.button("Clear filter", () -> load(kind, "", 0, back));
        var entries = rows(view, "rows");
        if (entries.isEmpty()) host.text("No matching records.");
        Runnable returnHere = () -> render(kind, query, offset, back, view);
        for (JSONObject row : entries) {
            String title = row.optString("title", "Record");
            String target = row.isNull("target") ? "" : row.optString("target");
            if (target.matches("[a-z0-9-]{1,128}")) host.button(title, () -> follow(target, returnHere));
            else host.heading(title);
            if (!row.optString("detail", "").isEmpty()) host.text(row.optString("detail"));
        }
        if (offset > 0) host.button("Previous page", () -> load(kind, query, offset - 25, back));
        int next = view.optInt("next", -1);
        if (next == offset + 25 && next <= 1_000_000) host.button("Next page", () -> load(kind, query, next, back));
    }

    private void follow(String target, Runnable back) {
        if (target.matches("document-[0-9]{1,19}")) {
            new Documents(host, back).open(Long.parseLong(target.substring(9)), null);
        } else if (target.matches("bill-[0-9]{1,19}")) {
            new Bills(host, back).openBill("/v1/company/bills/" + target.substring(5));
        } else if (target.equals("profit-loss")) {
            host.profitLoss(back);
        } else {
            open(target, back);
        }
    }
}
