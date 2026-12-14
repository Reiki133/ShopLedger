package com.shopledger.remote;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.DatePickerDialog;
import android.content.Intent;
import android.content.ClipData;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Bundle;
import android.text.InputType;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.widget.ArrayAdapter;
import android.widget.Button;
import android.widget.CheckBox;
import android.widget.CompoundButton;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.ScrollView;
import android.widget.Spinner;
import android.widget.TextView;
import android.widget.Toast;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.math.BigDecimal;
import java.time.LocalDate;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Calendar;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.Consumer;

public final class MainActivity extends Activity {
    private static final int INK = 0xff19302a, GREEN = 0xff24684f, PAPER = 0xfff6f7f3;
    private static final int CARD = 0xffffffff, MUTED = 0xff5c6b64, LINE = 0xffe0e5dd;
    private static final int SAVE_FILE = 10, READ_RECEIPT = 11, SCAN_QR = 12;
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private RemoteApi api;
    private RemoteApi.Session session;
    private Runnable back;
    private List<Object> initialForm;
    private AlertDialog busy;
    private Consumer<Uri> filePicked;
    private EditText pairField;
    private EditText pairIpField;
    private EditText pairPortField;
    LinearLayout body;
    JSONObject overview = new JSONObject();
    private int navTab = -1;

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        api = new RemoteApi(this);
        File[] leftovers = getCacheDir().listFiles((directory, name) -> name.startsWith("sl-transfer-"));
        if (leftovers != null) for (File file : leftovers) file.delete();
        login();
    }

    @Override protected void onDestroy() {
        if (busy != null) busy.dismiss();
        worker.shutdownNow();
        super.onDestroy();
    }

    @Override public void onBackPressed() {
        if (busy != null) return;
        if (back == null) {
            if (session != null && navTab > 0) goTab(0, this::home);
            else super.onBackPressed();
        } else action(this::leaveScreen);
    }

    void screen(String title, Runnable navigateBack) {
        back = navigateBack;
        initialForm = null;
        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(PAPER);
        LinearLayout banner = new LinearLayout(this);
        banner.setOrientation(LinearLayout.VERTICAL);
        banner.setPadding(dp(20), dp(8), dp(20), dp(12));
        banner.setBackgroundColor(INK);
        if (navigateBack != null) {
            TextView previous = label("< Back", 15, 0xffc5dda1);
            previous.setMinHeight(dp(48));
            previous.setGravity(android.view.Gravity.CENTER_VERTICAL);
            previous.setOnClickListener(v -> action(this::leaveScreen));
            banner.addView(previous);
        } else {
            banner.addView(label("SHOPLEDGER  /  REMOTE", 13, 0xffc5dda1));
        }
        TextView name = label(title, 24, Color.WHITE);
        name.setTypeface(null, Typeface.BOLD);
        banner.addView(name);
        root.addView(banner);
        ScrollView scroll = new ScrollView(this);
        scroll.setFillViewport(true);
        body = new LinearLayout(this);
        body.setOrientation(LinearLayout.VERTICAL);
        body.setPadding(dp(20), dp(14), dp(20), dp(24));
        body.setFocusableInTouchMode(true);
        scroll.addView(body);
        root.addView(scroll, new LinearLayout.LayoutParams(-1, 0, 1));
        if (session != null) root.addView(bottomNav());
        setContentView(root);
        body.requestFocus();
    }

    void setNavTab(int tab) { navTab = tab; }

    private void goTab(int tab, Runnable destination) {
        Runnable go = () -> { setNavTab(tab); destination.run(); };
        if (initialForm == null || initialForm.equals(formValues())) action(go);
        else new AlertDialog.Builder(this).setTitle("Discard unsaved changes?")
                .setMessage("Your changes on this screen have not been saved to the server.")
                .setNegativeButton("Keep editing", null)
                .setPositiveButton("Discard", (dialog, which) -> action(go)).show();
    }

    private LinearLayout bottomNav() {
        LinearLayout shell = new LinearLayout(this);
        shell.setOrientation(LinearLayout.VERTICAL);
        shell.setBackgroundColor(CARD);
        View rule = new View(this);
        rule.setBackgroundColor(LINE);
        shell.addView(rule, new LinearLayout.LayoutParams(-1, Math.max(1, dp(1))));
        LinearLayout bar = new LinearLayout(this);
        bar.setOrientation(LinearLayout.HORIZONTAL);
        String[] labels = {"Home", "Invoices", "Bills", "Reports", "More"};
        Runnable[] destinations = {
                this::home,
                () -> new Documents(this).show(),
                () -> new Bills(this).show(),
                this::reports,
                this::more
        };
        for (int i = 0; i < labels.length; i++) {
            int tab = i;
            boolean selected = tab == navTab;
            TextView item = label(labels[i], 12, selected ? Color.WHITE : MUTED);
            if (selected) item.setTypeface(null, Typeface.BOLD);
            item.setGravity(Gravity.CENTER);
            item.setContentDescription(labels[i]);
            item.setMinimumHeight(dp(56));
            item.setFocusable(true);
            item.setBackgroundColor(selected ? GREEN : CARD);
            item.setOnClickListener(clicked -> goTab(tab, destinations[tab]));
            bar.addView(item, new LinearLayout.LayoutParams(0, -2, 1));
        }
        shell.addView(bar);
        return shell;
    }

    void protectForm() { protectForm(formValues()); }

    void protectForm(List<Object> baseline) { initialForm = baseline; }

    List<Object> formValues() {
        List<Object> values = new ArrayList<>();
        collectFormValues(body, values);
        return values;
    }

    private static void collectFormValues(View view, List<Object> values) {
        if (view instanceof EditText field) values.add(value(field));
        else if (view instanceof Spinner field) values.add(field.getSelectedItemPosition());
        else if (view instanceof CompoundButton field) values.add(field.isChecked());
        else if (view instanceof ViewGroup group) {
            for (int i = 0; i < group.getChildCount(); i++) collectFormValues(group.getChildAt(i), values);
        }
    }

    private void leaveScreen() {
        Runnable destination = back;
        if (destination == null) return;
        if (initialForm == null || initialForm.equals(formValues())) {
            destination.run();
            return;
        }
        new AlertDialog.Builder(this).setTitle("Discard unsaved changes?")
                .setMessage("Your changes on this screen have not been saved to the server.")
                .setNegativeButton("Keep editing", null)
                .setPositiveButton("Discard", (dialog, which) -> action(destination)).show();
    }

    /** Fills the address, port and secret fields from a scanned QR code or pasted pairing text. */
    private void applyPairingText(String text) {
        try {
            RemoteApi.PairingFields fields = RemoteApi.pairingFields(text);
            if (pairField != null) pairField.setText(fields.secret());
            if (pairIpField != null && !fields.ip().isEmpty()) pairIpField.setText(fields.ip());
            if (pairPortField != null && !fields.port().isEmpty()) pairPortField.setText(fields.port());
        } catch (IllegalArgumentException ignored) {
            if (pairField != null) pairField.setText(text.trim());
        }
    }

    private void login() {
        setNavTab(-1);
        screen("Connect to your shop", null);
        RemoteApi.Profile profile = api.savedProfile();
        boolean savedPassword = profile != null && api.hasSavedPassword();
        if (profile == null) text("Start the server in ShopLedger on your computer. Scan its QR code to approve this phone.");
        else summaryCard("Approved server", java.net.URI.create(profile.server()).getAuthority(),
                savedPassword ? "Tap Connect to use the saved password" : "Enter the server password to connect");
        text("For LAN or VPN pairing, connect to the shop network. For direct access away from the shop, use the router's public IP address and forwarded port, or scan the server QR code.");
        LinearLayout pairing = collapsible("Pair a device", profile == null);
        buttonIn(pairing, "Scan server QR code", () -> startActivityForResult(
                com.shopledger.remote.qr.QrScannerActivity.createIntent(this), SCAN_QR));
        pairing.addView(label("Scanning fills the address, port and secret automatically and verifies the host exactly. Typing an address trusts the first certificate it sees and pins it from then on.", 13, MUTED));
        EditText addressIp = fieldIn(pairing, "Shop IP address", "");
        addressIp.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        addressIp.setSaveEnabled(false);
        addressIp.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        EditText addressPort = fieldIn(pairing, "Port", "8765");
        addressPort.setInputType(InputType.TYPE_CLASS_NUMBER);
        addressPort.setSaveEnabled(false);
        addressPort.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        pairIpField = addressIp;
        pairPortField = addressPort;
        EditText invite = fieldIn(pairing, "Secret key (from the host)", "");
        pairField = invite;
        invite.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_MULTI_LINE
                | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        invite.setMaxLines(4);
        invite.setSaveEnabled(false);
        invite.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        smallButtonIn(pairing, "Paste secret key", () -> {
            android.content.ClipboardManager clipboard = getSystemService(android.content.ClipboardManager.class);
            ClipData clip = clipboard == null ? null : clipboard.getPrimaryClip();
            CharSequence text = clip == null || clip.getItemCount() == 0 ? null : clip.getItemAt(0).getText();
            if (text == null || text.length() == 0) throw new IllegalArgumentException("No secret key on the clipboard.");
            applyPairingText(text.toString());
        });
        EditText username = field("Username", profile == null ? "owner" : profile.username());
        EditText password = secret("Server password");
        CheckBox remember = new CheckBox(this);
        remember.setText("Remember server password on this phone");
        remember.setChecked(savedPassword);
        body.addView(remember);
        if (savedPassword) {
            text("Leave the password blank to use the saved password for this pairing and username. Signing out keeps it saved.");
        }
        button("Connect", () -> {
            String secretText = value(invite), user = value(username).trim(), pass = value(password);
            boolean keep = remember.isChecked();
            if (user.isEmpty()) throw new IllegalArgumentException("Enter the server username.");
            if (pass.isEmpty() && !(api.hasSavedPassword() && RemoteApi.canUseSavedPassword(profile, secretText, user, keep))) {
                throw new IllegalArgumentException("Enter the server password to connect.");
            }
            password.setText("");
            run("Connecting securely...", false, () -> api.connect(value(addressIp), value(addressPort), secretText, user, pass, keep), connected -> {
                invite.setText("");
                pairField = null;
                pairIpField = null;
                pairPortField = null;
                session = connected.session();
                if (connected.passwordSaveFailed()) message("Connected, but Android could not save the password.");
                home();
                refresh(this::home);
            });
        });
        if (api.hasSavedPassword()) smallButton("Forget saved password", () -> forgetPassword(this::login));
    }

    private void forgetPassword(Runnable done) {
        run("Removing saved password...", false, () -> {
            if (!api.forgetPassword()) throw new IOException("Android could not confirm removal of the saved password.");
            return null;
        }, unused -> {
            done.run();
            message("Saved password removed. This phone is still paired.");
        });
    }

    void home() {
        setNavTab(0);
        screen(overview.optString("name", "Your shop"), null);
        if (!overview.has("name")) {
            text("Load your company from the host before opening records.");
            button("Refresh company", () -> refresh(this::home));
            smallButton("Sign out", this::signOut);
            return;
        }
        summaryPair("Receivables", money(receivablesTotal()), receivablesOpen() + " open invoice(s)",
                "Payables", money(payablesTotal()), payablesOpen() + " open bill(s)");
        heading("Quick actions");
        if (overview.optJSONObject("invoice_options") != null || overview.optJSONObject("bill_options") != null) {
            if (overview.optJSONObject("invoice_options") != null) row("New invoice", "Enter labour, parts and fees", () -> new Documents(this).newInvoice());
            if (overview.optJSONObject("bill_options") != null) row("New supplier bill", "Record a purchase or expense", () -> new Bills(this).newBill());
        } else {
            text("Read-only connection. Turn on Allow remote entry and posting in the desktop server settings, then reconnect.");
        }
        LinearLayout recentInvoices = collapsible("Recent invoices", true);
        List<JSONObject> documents = rows(overview, "documents");
        if (documents.isEmpty()) textIn(recentInvoices, "No recent documents.");
        for (int i = 0; i < documents.size() && i < 5; i++) {
            JSONObject document = documents.get(i);
            long id = document.optLong("id");
            String detail = document.optString("customer") + " | " + document.optString("date")
                    + " | " + document.optString("status") + " | " + money(document.optLong("total"))
                    + (document.isNull("due") ? "" : " | Balance: " + money(document.optLong("due")));
            rowIn(recentInvoices, document.optString("number", "Document"), detail,
                    id > 0 ? () -> { setNavTab(1); new Documents(this).open(id, document); } : null);
        }
        LinearLayout recentBills = collapsible("Recent bills", false);
        List<JSONObject> bills = rows(overview, "bills");
        if (bills.isEmpty()) textIn(recentBills, "No recent supplier bills.");
        for (int i = 0; i < bills.size() && i < 5; i++) {
            JSONObject bill = bills.get(i);
            long id = bill.optLong("id");
            String detail = bill.optString("supplier") + " | " + bill.optString("date")
                    + " | Total: " + money(bill.optLong("total"))
                    + " | Balance: " + money(bill.optLong("balance"));
            rowIn(recentBills, bill.optString("number", "Supplier bill"), detail,
                    id > 0 ? () -> { setNavTab(2); new Bills(this).openBill("/v1/company/bills/" + id); } : null);
        }
        if (overview.optBoolean("allow_backups")) {
            row("Download encrypted backup", "Encrypted archive for restoring on the host", this::backup);
        }
        button("Refresh company", () -> refresh(this::home));
        smallButton("Sign out", this::signOut);
    }

    private void signOut() {
        RemoteApi.Session active = session;
        clearSession();
        if (active != null) run("Signing out...", false, () -> {
            try { api.json(active, "DELETE", "/v1/auth/session", null); }
            catch (RemoteApi.HttpError error) { if (error.code != 401) throw error; }
            return null;
        }, unused -> message("Signed out."));
    }

    private void clearSession() {
        session = null;
        overview = new JSONObject();
        filePicked = null;
        login();
    }

    private void profitLoss() { profitLoss(this::home); }

    void profitLoss(Runnable back) { profitLoss(LocalDate.now().minusMonths(5).withDayOfMonth(1).toString(), date(), null, back); }

    private void profitLoss(String from, String to, JSONObject report, Runnable back) {
        screen("Profit and loss", back);
        EditText start = dateField("From", from);
        EditText end = dateField("Through", to);
        button("Run report", () -> {
            String first = value(start).trim(), last = value(end).trim();
            if (LocalDate.parse(first).isAfter(LocalDate.parse(last))) {
                throw new IllegalArgumentException("The start date must be on or before the end date.");
            }
            get("/v1/company/profit-loss/" + first + "/" + last, result -> profitLoss(first, last, result, back));
        });
        if (report != null) renderProfitLossInto(body, report);
    }

    private void renderProfitLossInto(LinearLayout parent, JSONObject report) {
        var monthly = rows(report, "monthly");
        if (!monthly.isEmpty()) {
            headingIn(parent, "Monthly trend");
            textIn(parent, "Revenue, expenses and net profit");
            parent.addView(new ProfitChart(this, monthly), new LinearLayout.LayoutParams(-1, dp(210)));
            LinearLayout monthlyValues = collapsibleIn(parent, "Monthly values", false);
            for (JSONObject month : monthly) rowIn(monthlyValues, month.optString("month"),
                    "Revenue " + money(month.optLong("revenue")) + " | Expenses " + money(month.optLong("expenses"))
                            + " | Net " + money(month.optLong("net")), null);
        }
        JSONArray previous = report.optJSONArray("previous");
        for (JSONObject row : rows(report, "rows")) {
            if ("Net profit".equals(row.optString("label"))) {
                summaryCardIn(parent, "Net profit", row.optString("selected"),
                        row.isNull("previous") ? "" : "Prior: " + row.optString("previous"));
                break;
            }
        }
        rowIn(parent, "Comparison", previous == null ? report.optString("from") + " to " + report.optString("to")
                : previous.optString(0) + " to " + previous.optString(1), null);
        for (JSONObject row : rows(report, "rows")) {
            rowIn(parent, row.optString("label"),
                    row.optString("selected") + (row.isNull("previous") ? "" : "   |   Prior: " + row.optString("previous")), null);
        }
    }

    void reports() {
        setNavTab(3);
        screen("Reports", null);
        if (!overview.has("name")) {
            text("Load your company from the host before opening records.");
            button("Refresh company", () -> refresh(this::reports));
            return;
        }
        LinearLayout financial = collapsible("Financial reports", true);
        rowIn(financial, "Profit & loss", "Monthly graph, posted income, costs and margins", () -> profitLoss(this::reports));
        String[][] links = {
                {"Receivables aging", "receivables-aging", "Open customer invoices grouped by days past due"},
                {"Payables aging", "payables-aging", "Open supplier bills grouped by days past due"},
                {"Balance sheet", "balance-sheet", "Assets, liabilities and equity through today"},
                {"Trial balance", "trial-balance", "Debit and credit balances through today"},
                {"Cash flow", "cash-flow", "Posted cash and bank activity for the month to date"},
                {"Customer receipts", "customer-receipts", "Payments and deposits received this month by method"},
                {"GST/HST working paper", "hst", "Current calendar quarter; not a filed return"},
                {"Previous quarter GST/HST", "hst-previous-quarter", "Previous calendar quarter working paper"},
                {"Saved GST/HST returns", "hst-returns", "Saved return snapshots"}
        };
        for (String[] link : links) {
            rowIn(financial, link[0], link[2], () -> openReport(link[1]));
        }
        LinearLayout loaded = collapsible("From the loaded company", false);
        summaryCardIn(loaded, "Open receivables", money(receivablesTotal()),
                receivablesOpen() + " open invoice(s) in the loaded overview");
        summaryCardIn(loaded, "Open payables", money(payablesTotal()),
                payablesOpen() + " open bill(s) in the loaded overview");
        rowIn(loaded, "Recent invoices", "Fallback list from the company overview",
                () -> showReportFallback("receivables-aging"));
        rowIn(loaded, "Recent bills", "Fallback list from the company overview",
                () -> showReportFallback("payables-aging"));
        if (!overview.optBoolean("mobile_workspaces")) {
            text("Update the ShopLedger host to load live report workspaces. Fallback lists use the loaded overview.");
        }
    }

    private void openReport(String kind) {
        if (!overview.optBoolean("mobile_workspaces")) {
            showReportFallback(kind);
            return;
        }
        workspaceReport(kind, "", 0);
    }

    private void workspaceReport(String kind, String query, int offset) {
        if (!kind.matches("[a-z0-9-]{1,128}") || offset < 0 || offset > 1_000_000 || offset % 25 != 0) {
            throw new IllegalArgumentException("Invalid workspace link.");
        }
        LinearLayout screenBody = body;
        postOr("/v1/company/workspaces/" + kind, obj("query", query, "offset", offset), view -> {
            if (body == screenBody) renderWorkspaceReport(kind, query, offset, view);
        }, () -> showReportFallback(kind));
    }

    private void renderWorkspaceReport(String kind, String query, int offset, JSONObject view) {
        setNavTab(3);
        screen(view.optString("title", "Report"), this::reports);
        if (!view.optString("subtitle", "").isEmpty()) text(view.optString("subtitle"));
        text("Read-only view");
        EditText filter = field("Filter report", query);
        button("Apply filter", () -> {
            String term = value(filter).trim();
            if (RemoteApi.utf8(term).length > 160) throw new IllegalArgumentException("Use a shorter search term.");
            workspaceReport(kind, term, 0);
        });
        if (!query.isEmpty()) smallButton("Clear filter", () -> workspaceReport(kind, "", 0));
        List<JSONObject> entries = rows(view, "rows");
        if (entries.isEmpty()) text("No matching records.");
        Runnable returnHere = () -> renderWorkspaceReport(kind, query, offset, view);
        for (JSONObject entry : entries) {
            String title = entry.optString("title", "Record");
            String detail = entry.optString("detail", "");
            String target = entry.isNull("target") ? "" : entry.optString("target");
            row(title, detail, target.matches("[a-z0-9-]{1,128}")
                    ? () -> followReportTarget(target, returnHere) : null);
        }
        if (offset > 0) smallButton("Previous page", () -> workspaceReport(kind, query, offset - 25));
        int next = view.optInt("next", -1);
        if (next == offset + 25 && next <= 1_000_000) {
            smallButton("Next page", () -> workspaceReport(kind, query, next));
        }
    }

    private void followReportTarget(String target, Runnable back) {
        if (target.matches("document-[0-9]{1,19}")) {
            setNavTab(1);
            new Documents(this, back).open(Long.parseLong(target.substring(9)), null);
        } else if (target.matches("bill-[0-9]{1,19}")) {
            setNavTab(2);
            new Bills(this, back).openBill("/v1/company/bills/" + target.substring(5));
        } else if (target.equals("profit-loss")) {
            profitLoss(back);
        } else {
            workspaceReport(target, "", 0);
        }
    }

    private void showReportFallback(String kind) {
        setNavTab(3);
        screen(reportTitle(kind), this::reports);
        text("Live report unavailable from the host. Showing lists from the loaded company overview.");
        summaryPair("Receivables", money(receivablesTotal()), receivablesOpen() + " open invoice(s)",
                "Payables", money(payablesTotal()), payablesOpen() + " open bill(s)");
        if ("receivables-aging".equals(kind)) {
            heading("Open invoices");
            boolean any = false;
            for (JSONObject document : rows(overview, "documents")) {
                long due = document.optLong("due");
                if (document.isNull("due") || due <= 0) continue;
                any = true;
                long id = document.optLong("id");
                row(document.optString("number", "Document"),
                        document.optString("customer") + " | " + document.optString("date")
                                + " | " + document.optString("status") + " | Balance: " + money(due),
                        id > 0 ? () -> { setNavTab(1); new Documents(this).open(id, document); } : null);
            }
            if (!any) text("No open invoices in the loaded overview.");
        } else if ("payables-aging".equals(kind)) {
            heading("Open bills");
            boolean any = false;
            for (JSONObject bill : rows(overview, "bills")) {
                long balance = bill.optLong("balance");
                if (bill.optBoolean("voided") || balance <= 0) continue;
                any = true;
                long id = bill.optLong("id");
                row(bill.optString("number", "Supplier bill"),
                        bill.optString("supplier") + " | " + bill.optString("date")
                                + " | Balance: " + money(balance),
                        id > 0 ? () -> { setNavTab(2); new Bills(this).openBill("/v1/company/bills/" + id); } : null);
            }
            if (!any) text("No open bills in the loaded overview.");
        }
        LinearLayout all = collapsible("All loaded records", false);
        headingIn(all, "Recent invoices");
        List<JSONObject> documents = rows(overview, "documents");
        if (documents.isEmpty()) textIn(all, "No recent documents.");
        for (int i = 0; i < documents.size() && i < 10; i++) {
            JSONObject document = documents.get(i);
            long id = document.optLong("id");
            rowIn(all, document.optString("number", "Document"),
                    document.optString("customer") + " | " + document.optString("date")
                            + " | " + money(document.optLong("total")),
                    id > 0 ? () -> { setNavTab(1); new Documents(this).open(id, document); } : null);
        }
        headingIn(all, "Recent bills");
        List<JSONObject> bills = rows(overview, "bills");
        if (bills.isEmpty()) textIn(all, "No recent supplier bills.");
        for (int i = 0; i < bills.size() && i < 10; i++) {
            JSONObject bill = bills.get(i);
            long id = bill.optLong("id");
            rowIn(all, bill.optString("number", "Supplier bill"),
                    bill.optString("supplier") + " | " + bill.optString("date")
                            + " | " + money(bill.optLong("total")),
                    id > 0 ? () -> { setNavTab(2); new Bills(this).openBill("/v1/company/bills/" + id); } : null);
        }
    }

    private static String reportTitle(String kind) {
        return switch (kind) {
            case "receivables-aging" -> "Receivables aging";
            case "payables-aging" -> "Payables aging";
            case "balance-sheet" -> "Balance sheet";
            case "trial-balance" -> "Trial balance";
            case "cash-flow" -> "Cash flow";
            case "customer-receipts" -> "Customer receipts";
            case "hst" -> "GST/HST working paper";
            case "hst-previous-quarter" -> "Previous quarter GST/HST";
            case "hst-returns" -> "Saved GST/HST returns";
            default -> "Reports";
        };
    }

    void more() {
        setNavTab(4);
        screen("More", null);
        if (overview.has("name")) {
            heading(overview.optString("name"));
            if (session != null) {
                text(session.profile().username() + " | " + session.profile().server());
            }
            summaryPair("Receivables", money(receivablesTotal()), receivablesOpen() + " open invoice(s)",
                    "Payables", money(payablesTotal()), payablesOpen() + " open bill(s)");
        } else {
            text("Load your company from the host before opening records.");
        }
        heading("Workspace");
        if (overview.optBoolean("mobile_workspaces")) {
            row("Customers and vehicles", "Find customers, vehicles, and service history",
                    () -> new Workspaces(this).open("customers", this::more));
            row("Suppliers", "Find supplier accounts and bills",
                    () -> new Workspaces(this).open("suppliers", this::more));
            row("Business workspaces", "Dashboard, employees, banking, journals and settings",
                    () -> new Workspaces(this).show());
        } else {
            text("Update the ShopLedger host to access the additional business workspaces.");
        }
        row("Reports", "Profit and loss, aging, balances and tax papers", this::reports);
        if (overview.optBoolean("allow_backups")) {
            row("Download encrypted backup", "Encrypted archive for restoring on the host", this::backup);
        }
        heading("Company");
        button("Refresh company", () -> refresh(this::more));
        if (api.hasSavedPassword()) smallButton("Forget saved password", () -> forgetPassword(this::more));
        button("Sign out", this::signOut);
    }

    private long receivablesTotal() {
        long total = 0;
        for (JSONObject document : rows(overview, "documents")) {
            if (!document.isNull("due")) total += Math.max(0, document.optLong("due"));
        }
        return total;
    }

    private int receivablesOpen() {
        int count = 0;
        for (JSONObject document : rows(overview, "documents")) {
            if (!document.isNull("due") && document.optLong("due") > 0) count++;
        }
        return count;
    }

    private long payablesTotal() {
        long total = 0;
        for (JSONObject bill : rows(overview, "bills")) {
            if (!bill.optBoolean("voided")) total += Math.max(0, bill.optLong("balance"));
        }
        return total;
    }

    private int payablesOpen() {
        int count = 0;
        for (JSONObject bill : rows(overview, "bills")) {
            if (!bill.optBoolean("voided") && bill.optLong("balance") > 0) count++;
        }
        return count;
    }

    private void backup() {
        screen("Encrypted backup", this::home);
        text("Choose a separate backup password. You will need it to recover the archive on the host.");
        EditText password = secret("Backup password");
        EditText repeat = secret("Confirm backup password");
        button("Choose where to save", () -> {
            String pass = value(password);
            int bytes = RemoteApi.utf8(pass).length;
            if (bytes < 12 || bytes > 1024 || pass.indexOf('\n') >= 0 || pass.indexOf('\r') >= 0 || pass.indexOf(0) >= 0) {
                throw new IllegalArgumentException("Use a backup password of 12 to 1024 bytes without line breaks.");
            }
            if (!pass.equals(value(repeat))) throw new IllegalArgumentException("Backup passwords do not match.");
            password.setText("");
            repeat.setText("");
            saveFile("/v1/company/backup", "ShopLedger-" + date() + ".slbak", "application/octet-stream",
                    RemoteApi.BACKUP_LIMIT, obj("password", pass));
        });
    }

    void refresh(Runnable done) {
        get("/v1/company/overview", result -> { overview = result; done.run(); });
    }

    void get(String path, Consumer<JSONObject> done) { request("GET", path, null, done, null); }
    void post(String path, JSONObject payload, Consumer<JSONObject> done) { request("POST", path, payload, done, null); }
    void getOr(String path, Consumer<JSONObject> done, Runnable fallback) { request("GET", path, null, done, fallback); }
    void postOr(String path, JSONObject payload, Consumer<JSONObject> done, Runnable fallback) {
        request("POST", path, payload, done, fallback);
    }

    void lookupEntry(JSONObject payload, Consumer<JSONObject> done, Consumer<Boolean> failed) {
        RemoteApi.Session active = activeSession();
        worker.execute(() -> {
            try {
                JSONObject result = api.json(active, "POST", "/v1/company/entry-options", payload);
                runOnUiThread(() -> {
                    if (!isFinishing() && !isDestroyed() && session == active) done.accept(result);
                });
            } catch (Exception error) {
                runOnUiThread(() -> {
                    if (isFinishing() || isDestroyed() || session != active) return;
                    boolean expired = error instanceof RemoteApi.HttpError http && http.code == 401;
                    failed.accept(expired);
                    if (expired) clearSession();
                });
            }
        });
    }

    private void request(String method, String path, JSONObject payload, Consumer<JSONObject> done, Runnable fallback) {
        RemoteApi.Session active = activeSession();
        Consumer<Throwable> onFailure = fallback == null ? null : error -> fallback.run();
        run("Contacting ShopLedger...", true, () -> api.json(active, method, path, payload), done, onFailure);
    }

    void download(String path, String suggestedName, String mime, int limit) {
        saveFile(path, suggestedName, mime, limit, null);
    }

    private void saveFile(String path, String name, String mime, int limit, JSONObject payload) {
        RemoteApi.Session active = activeSession();
        Intent pick = new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
                .setType(mime).putExtra(Intent.EXTRA_TITLE, name);
        launchPicker(pick, SAVE_FILE, uri -> run("Downloading...", true, () -> {
            File temporary = File.createTempFile("sl-transfer-", ".part", getCacheDir());
            try {
                try (OutputStream cache = new FileOutputStream(temporary)) { api.file(active, path, payload, cache, limit); }
                if (temporary.length() == 0) throw new IOException("The server returned an empty file.");
                try (InputStream in = new FileInputStream(temporary);
                     OutputStream out = getContentResolver().openOutputStream(uri, "wt")) {
                    if (out == null) throw new IOException("The selected location could not be written.");
                    RemoteApi.copyBounded(in, out, limit);
                }
            } finally {
                temporary.delete();
            }
            return name;
        }, saved -> {
            if (payload != null) message("Saved " + saved + ".");
            else showSavedFile(uri, saved, mime);
        }));
    }

    private void showSavedFile(Uri uri, String name, String mime) {
        new AlertDialog.Builder(this).setTitle("File saved").setMessage(name)
                .setNegativeButton("Close", null)
                .setNeutralButton("Share", (dialog, which) -> action(() -> openSavedFile(uri, mime, true)))
                .setPositiveButton("Open", (dialog, which) -> action(() -> openSavedFile(uri, mime, false))).show();
    }

    private void openSavedFile(Uri uri, String mime, boolean share) {
        Intent intent = share ? new Intent(Intent.ACTION_SEND).setType(mime).putExtra(Intent.EXTRA_STREAM, uri)
                : new Intent(Intent.ACTION_VIEW).setDataAndType(uri, mime);
        intent.setClipData(ClipData.newRawUri("ShopLedger file", uri));
        intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        try {
            startActivity(share ? Intent.createChooser(intent, "Share ShopLedger file") : intent);
        } catch (android.content.ActivityNotFoundException error) {
            showError("No installed app can open this file type. The file is still saved.");
        }
    }

    void uploadReceipt(String path, Runnable done) {
        RemoteApi.Session active = activeSession();
        Intent pick = new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
                .setType("image/*").putExtra(Intent.EXTRA_MIME_TYPES, new String[]{"image/png", "image/jpeg"});
        launchPicker(pick, READ_RECEIPT, uri -> run("Uploading receipt...", true, () -> {
            ByteArrayOutputStream data = new ByteArrayOutputStream();
            try (InputStream in = getContentResolver().openInputStream(uri)) {
                if (in == null) throw new IOException("The selected image could not be opened.");
                RemoteApi.copyBounded(in, data, RemoteApi.RECEIPT_LIMIT);
            }
            byte[] bytes = data.toByteArray();
            try {
                String type;
                if (bytes.length >= 8 && bytes[0] == (byte) 0x89 && bytes[1] == 'P' && bytes[2] == 'N' && bytes[3] == 'G') type = "image/png";
                else if (bytes.length >= 3 && bytes[0] == (byte) 0xff && bytes[1] == (byte) 0xd8 && bytes[2] == (byte) 0xff) type = "image/jpeg";
                else throw new IOException("Choose a PNG or JPEG receipt image.");
                api.upload(active, path, bytes, type);
            } finally {
                Arrays.fill(bytes, (byte) 0);
            }
            return null;
        }, unused -> { message("Receipt uploaded."); done.run(); }));
    }

    private void launchPicker(Intent intent, int code, Consumer<Uri> result) {
        filePicked = result;
        try { startActivityForResult(intent, code); }
        catch (RuntimeException error) { filePicked = null; throw new IllegalArgumentException("Android's file picker is unavailable."); }
    }

    @Override protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (request == SCAN_QR) {
            String text = com.shopledger.remote.qr.QrScannerActivity.resultText(data);
            if (result == RESULT_OK && text != null && pairField != null) {
                applyPairingText(text);
                message("QR code scanned — address, port and secret filled in.");
            }
            else {
                String error = com.shopledger.remote.qr.QrScannerActivity.resultError(data);
                if (error != null) showError(error);
            }
            return;
        }
        if (request != SAVE_FILE && request != READ_RECEIPT) return;
        Consumer<Uri> callback = filePicked;
        filePicked = null;
        if (result == RESULT_OK && data != null && data.getData() != null && callback != null) {
            action(() -> callback.accept(data.getData()));
        }
    }

    private RemoteApi.Session activeSession() {
        if (session == null) throw new IllegalArgumentException("Sign in before opening company records.");
        return session;
    }

    private interface Job<T> { T run() throws Exception; }

    private <T> void run(String status, boolean authenticated, Job<T> job, Consumer<T> done) {
        run(status, authenticated, job, done, null);
    }

    private <T> void run(String status, boolean authenticated, Job<T> job, Consumer<T> done,
                         Consumer<Throwable> onFailure) {
        if (busy != null) return;
        ProgressBar progress = new ProgressBar(this);
        LinearLayout content = new LinearLayout(this);
        content.setGravity(android.view.Gravity.CENTER);
        content.setPadding(dp(20), dp(16), dp(20), dp(16));
        content.addView(progress);
        busy = new AlertDialog.Builder(this).setTitle(status).setView(content).setCancelable(false).show();
        worker.execute(() -> {
            try {
                T value = job.run();
                runOnUiThread(() -> { if (finishJob()) action(() -> done.accept(value)); });
            } catch (Exception error) {
                runOnUiThread(() -> {
                    if (!finishJob()) return;
                    if (authenticated && error instanceof RemoteApi.HttpError http && http.code == 401) {
                        clearSession();
                        showError("Your session ended or the device is no longer approved. Connect again to sign in.");
                        return;
                    } else if (error instanceof RemoteApi.SavedPasswordError) {
                        login();
                    } else if (onFailure != null) {
                        action(() -> onFailure.accept(error));
                        return;
                    }
                    String detail;
                    if (error instanceof RemoteApi.HttpError || error instanceof IllegalArgumentException) detail = error.getMessage();
                    else if (error instanceof java.net.SocketTimeoutException) detail = "The request timed out. Refresh before repeating any changes.";
                    else if (error instanceof javax.net.ssl.SSLException) detail = "Could not verify the host certificate. For LAN or direct access, use a fresh pairing link from the running host.";
                    else if (error instanceof java.net.UnknownHostException || error instanceof java.net.ConnectException
                            || error instanceof java.net.NoRouteToHostException) detail = "Host unreachable. Check that the host is running and its firewall allows the port. Use the shop network for LAN or check the router's forwarded port for direct access.";
                    else if (error instanceof IOException && error.getMessage() != null) detail = error.getMessage();
                    else detail = "Could not complete the ShopLedger request.";
                    showError(detail);
                });
            }
        });
    }

    private boolean finishJob() {
        if (isFinishing() || isDestroyed()) return false;
        if (busy != null) busy.dismiss();
        busy = null;
        return true;
    }

    void action(Runnable task) {
        if (busy != null) return;
        try { task.run(); }
        catch (IllegalArgumentException error) { showError(error.getMessage()); }
        catch (java.time.DateTimeException error) { showError("Enter a valid date in YYYY-MM-DD format."); }
    }

    private void showError(String detail) {
        new AlertDialog.Builder(this).setTitle("ShopLedger").setMessage(detail == null ? "Could not complete the operation." : detail)
                .setPositiveButton("Close", null).show();
    }

    void confirm(String prompt, Runnable task) {
        new AlertDialog.Builder(this).setTitle("Confirm operation").setMessage(prompt)
                .setNegativeButton("Cancel", null).setPositiveButton("Confirm", (dialog, which) -> action(task)).show();
    }

    void message(String text) { Toast.makeText(this, text, Toast.LENGTH_LONG).show(); }
    void text(String text) { textIn(body, text); }

    void textIn(LinearLayout parent, String text) {
        parent.addView(label(text, 16, INK));
    }

    void heading(String text) { headingIn(body, text); }

    void headingIn(LinearLayout parent, String text) {
        TextView view = label(text, 18, INK);
        view.setPadding(0, dp(10), 0, dp(3));
        view.setTypeface(null, Typeface.BOLD);
        parent.addView(view);
    }

    void button(String text, Runnable callback) { buttonIn(body, text, callback); }

    void buttonIn(LinearLayout parent, String text, Runnable callback) {
        Button view = new Button(this);
        view.setText(text);
        view.setAllCaps(false);
        view.setTextColor(Color.WHITE);
        view.setBackgroundTintList(ColorStateList.valueOf(GREEN));
        view.setMinHeight(dp(48));
        view.setOnClickListener(clicked -> action(callback));
        parent.addView(view, new LinearLayout.LayoutParams(-1, -2));
    }

    void smallButton(String text, Runnable callback) { smallButtonIn(body, text, callback); }

    void smallButtonIn(LinearLayout parent, String text, Runnable callback) {
        TextView view = label(text, 14, GREEN);
        view.setTypeface(null, Typeface.BOLD);
        view.setMinHeight(dp(40));
        view.setGravity(Gravity.CENTER_VERTICAL);
        view.setFocusable(true);
        view.setContentDescription(text);
        view.setOnClickListener(clicked -> action(callback));
        parent.addView(view, new LinearLayout.LayoutParams(-2, -2));
    }

    EditText field(String name, String initial) { return fieldIn(body, name, initial); }

    EditText fieldIn(LinearLayout parent, String name, String initial) {
        TextView label = label(name, 14, INK);
        label.setPadding(0, dp(8), 0, 0);
        parent.addView(label);
        EditText field = new EditText(this);
        field.setId(View.generateViewId());
        label.setLabelFor(field.getId());
        field.setSingleLine(true);
        field.setText(initial);
        parent.addView(field, new LinearLayout.LayoutParams(-1, -2));
        return field;
    }

    EditText dateField(String name, String initial) { return dateFieldIn(body, name, initial); }

    EditText dateFieldIn(LinearLayout parent, String name, String initial) {
        EditText field = fieldIn(parent, name, initial);
        field.setHint("YYYY-MM-DD");
        field.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        field.setShowSoftInputOnFocus(false);
        field.setOnClickListener(clicked -> showDatePicker(field));
        return field;
    }

    private void showDatePicker(EditText target) {
        LocalDate initial;
        try {
            initial = LocalDate.parse(value(target).trim());
        } catch (RuntimeException error) {
            initial = LocalDate.now();
        }
        Calendar calendar = Calendar.getInstance();
        calendar.set(initial.getYear(), initial.getMonthValue() - 1, initial.getDayOfMonth());
        DatePickerDialog picker = new DatePickerDialog(this, (view, year, month, day) ->
                target.setText(String.format(Locale.ROOT, "%04d-%02d-%02d", year, month + 1, day)),
                calendar.get(Calendar.YEAR), calendar.get(Calendar.MONTH), calendar.get(Calendar.DAY_OF_MONTH));
        picker.setButton(DatePickerDialog.BUTTON_NEUTRAL, "Type date", (dialog, which) -> {
            target.requestFocus();
            target.setSelection(target.length());
            target.post(() -> {
                var keyboard = getSystemService(android.view.inputmethod.InputMethodManager.class);
                if (keyboard != null) keyboard.showSoftInput(target, android.view.inputmethod.InputMethodManager.SHOW_IMPLICIT);
            });
        });
        picker.show();
    }

    EditText moneyField(String name, String initial) { return moneyFieldIn(body, name, initial); }

    EditText moneyFieldIn(LinearLayout parent, String name, String initial) {
        EditText field = fieldIn(parent, name, initial);
        field.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        field.setHint("0.00");
        field.setOnFocusChangeListener((view, focused) -> {
            if (focused || value(field).trim().isEmpty()) return;
            String raw = value(field).trim();
            if (raw.matches("[+-]?(?:[0-9]+(?:\\.[0-9]{0,2})?|\\.[0-9]{1,2})")) return;
            try { field.setText(BigDecimal.valueOf(cents(field), 2).toPlainString()); }
            catch (IllegalArgumentException ignored) { /* Keep invalid input available for correction. */ }
        });
        return field;
    }

    private EditText secret(String name) {
        EditText field = field(name, "");
        field.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD);
        field.setSaveEnabled(false);
        field.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        return field;
    }

    Spinner choices(String name, List<String> choices) { return choicesIn(body, name, choices); }

    Spinner choicesIn(LinearLayout parent, String name, List<String> choices) {
        TextView label = label(name, 14, INK);
        label.setPadding(0, dp(8), 0, 0);
        parent.addView(label);
        Spinner field = new Spinner(this, Spinner.MODE_DIALOG);
        field.setId(View.generateViewId());
        label.setLabelFor(field.getId());
        field.setPrompt(name);
        field.setMinimumHeight(dp(48));
        ArrayAdapter<String> entries = new ArrayAdapter<>(this, android.R.layout.simple_spinner_item, choices);
        entries.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
        field.setAdapter(entries);
        parent.addView(field, new LinearLayout.LayoutParams(-1, -2));
        return field;
    }

    LinearLayout cardContainer() {
        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        GradientDrawable background = new GradientDrawable();
        background.setShape(GradientDrawable.RECTANGLE);
        background.setCornerRadius(dp(12));
        background.setColor(CARD);
        background.setStroke(Math.max(1, dp(1)), LINE);
        card.setBackground(background);
        card.setPadding(dp(12), dp(12), dp(12), dp(12));
        return card;
    }

    void summaryCard(String label, String value, String detail) { summaryCardIn(body, label, value, detail); }

    void summaryCardIn(LinearLayout parent, String titleText, String value, String detail) {
        addSummaryCard(parent, titleText, value, detail, 0, 0, -1);
    }

    void summaryPair(String firstLabel, String firstValue, String firstDetail,
                     String secondLabel, String secondValue, String secondDetail) {
        LinearLayout pair = new LinearLayout(this);
        pair.setOrientation(LinearLayout.HORIZONTAL);
        body.addView(pair);
        addSummaryCard(pair, firstLabel, firstValue, firstDetail, 0, dp(6), 0);
        addSummaryCard(pair, secondLabel, secondValue, secondDetail, dp(6), 0, 0);
    }

    private void addSummaryCard(LinearLayout parent, String titleText, String value, String detail,
                                int left, int right, int width) {
        LinearLayout card = cardContainer();
        card.addView(label(titleText, 12, MUTED));
        TextView amount = label(value, 20, INK);
        amount.setTypeface(null, Typeface.BOLD);
        amount.setPadding(0, dp(2), 0, 0);
        card.addView(amount);
        if (!detail.isEmpty()) card.addView(label(detail, 13, MUTED));
        LinearLayout.LayoutParams params = width < 0
                ? new LinearLayout.LayoutParams(-1, -2)
                : new LinearLayout.LayoutParams(0, -2, 1);
        params.setMargins(left, 0, right, dp(10));
        parent.addView(card, params);
    }

    void row(String primary, String secondary, Runnable tap) { rowIn(body, primary, secondary, tap); }

    void rowIn(LinearLayout parent, String primary, String secondary, Runnable tap) {
        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(dp(12), dp(10), dp(12), dp(10));
        row.setMinimumHeight(dp(48));
        LinearLayout texts = new LinearLayout(this);
        texts.setOrientation(LinearLayout.VERTICAL);
        TextView title = label(primary, 15, INK);
        title.setTypeface(null, Typeface.BOLD);
        texts.addView(title);
        if (!secondary.isEmpty()) texts.addView(label(secondary, 13, MUTED));
        row.addView(texts, new LinearLayout.LayoutParams(0, -2, 1));
        if (tap != null) {
            row.addView(label("\u203A", 20, GREEN));
            row.setFocusable(true);
            row.setClickable(true);
            android.util.TypedValue ripple = new android.util.TypedValue();
            if (getTheme().resolveAttribute(android.R.attr.selectableItemBackground, ripple, true)) {
                row.setBackgroundResource(ripple.resourceId);
            }
            row.setContentDescription(primary);
            row.setOnClickListener(clicked -> action(tap));
        }
        parent.addView(row);
        dividerIn(parent);
    }

    void dividerIn(LinearLayout parent) {
        View divider = new View(this);
        divider.setBackgroundColor(LINE);
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(-1, Math.max(1, dp(1)));
        params.setMargins(0, dp(4), 0, dp(4));
        parent.addView(divider, params);
    }

    LinearLayout collapsible(String title, boolean expanded) { return collapsibleIn(body, title, expanded); }

    LinearLayout collapsibleIn(LinearLayout parent, String title, boolean expanded) {
        LinearLayout content = new LinearLayout(this);
        content.setOrientation(LinearLayout.VERTICAL);
        content.setVisibility(expanded ? View.VISIBLE : View.GONE);
        TextView header = label((expanded ? "-  " : "+  ") + title, 15, INK);
        header.setTypeface(null, Typeface.BOLD);
        header.setMinHeight(dp(48));
        header.setPadding(0, dp(4), 0, dp(4));
        header.setGravity(Gravity.CENTER_VERTICAL);
        header.setFocusable(true);
        header.setContentDescription(title);
        boolean[] open = {expanded};
        header.setOnClickListener(clicked -> {
            open[0] = !open[0];
            content.setVisibility(open[0] ? View.VISIBLE : View.GONE);
            header.setText((open[0] ? "-  " : "+  ") + title);
        });
        parent.addView(header);
        parent.addView(content);
        return content;
    }

    private TextView label(String content, int size, int color) {
        TextView label = new TextView(this);
        label.setText(content);
        label.setTextSize(size);
        label.setTextColor(color);
        return label;
    }

    int dp(int size) { return Math.round(size * getResources().getDisplayMetrics().density); }
    static String value(EditText field) { return field.getText().toString(); }
    static String date() { return LocalDate.now().toString(); }
    static String money(long amount) { return String.format(Locale.CANADA, "$%,.2f", BigDecimal.valueOf(amount, 2)); }

    static long cents(EditText field) {
        String text = value(field).trim().replace("$", "").replace(",", "");
        try {
            if (text.matches("[+-]?(?:[0-9]+(?:\\.[0-9]{0,2})?|\\.[0-9]{1,2})")) {
                long amount = new BigDecimal(text).movePointRight(2).longValueExact();
                if (amount < -100_000_000_000L || amount > 100_000_000_000L) throw new ArithmeticException();
                return amount;
            }
            if (text.matches("[+-]?[0-9.]+")) throw new IllegalArgumentException();
            return AmountExpression.cents(text);
        } catch (ArithmeticException | IllegalArgumentException error) {
            throw new IllegalArgumentException("Enter a valid amount or calculation, such as 2*45.50.");
        }
    }

    static JSONObject obj(Object... pairs) {
        JSONObject object = new JSONObject();
        try {
            for (int i = 0; i < pairs.length; i += 2) object.put((String) pairs[i], pairs[i + 1]);
            return object;
        } catch (JSONException error) { throw new IllegalArgumentException("Invalid ShopLedger request values."); }
    }

    static List<JSONObject> rows(JSONObject parent, String property) {
        JSONArray values = parent.optJSONArray(property);
        List<JSONObject> rows = new ArrayList<>();
        if (values != null) for (int i = 0; i < values.length(); i++) {
            JSONObject row = values.optJSONObject(i);
            if (row != null) rows.add(row);
        }
        return rows;
    }
}
