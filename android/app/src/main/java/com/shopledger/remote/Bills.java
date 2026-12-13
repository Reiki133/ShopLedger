package com.shopledger.remote;

import android.text.Editable;
import android.text.InputType;
import android.text.TextWatcher;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.Spinner;
import android.widget.TextView;
import android.graphics.Typeface;

import org.json.JSONArray;
import org.json.JSONObject;

import java.nio.charset.StandardCharsets;
import java.text.ParsePosition;
import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Date;
import java.util.GregorianCalendar;
import java.util.List;
import java.util.Locale;
import java.util.regex.Pattern;

import static com.shopledger.remote.MainActivity.cents;
import static com.shopledger.remote.MainActivity.date;
import static com.shopledger.remote.MainActivity.money;
import static com.shopledger.remote.MainActivity.obj;
import static com.shopledger.remote.MainActivity.rows;

final class Bills {
    private static final String ROOT = "/v1/company/bills";
    private static final int MAX_LINES = 6;
    private static final long MAX_NET = 100_000_000_000L;
    private static final int JSON_BODY_LIMIT = 4096;
    private static final int RECEIPT_DOWNLOAD_LIMIT = 32 * 1024 * 1024;
    private static final Pattern RECEIPT_NAME = Pattern.compile(
            "[a-z0-9][a-z0-9_.-]*\\.(png|jpe?g)", Pattern.CASE_INSENSITIVE);
    private static final Pattern RESERVED_NAME = Pattern.compile(
            "CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9]", Pattern.CASE_INSENSITIVE);

    private final MainActivity a;
    private final Runnable linkedBack;
    private String query = "";
    private JSONObject results;
    private boolean listNeedsRefresh;

    Bills(MainActivity activity) {
        this(activity, null);
    }

    Bills(MainActivity activity, Runnable linkedBack) {
        this.a = activity;
        this.linkedBack = linkedBack;
    }

    void newBill() {
        JSONObject options = a.overview.optJSONObject("bill_options");
        if (options == null) throw new IllegalArgumentException("Bill entry is disabled on the host.");
        new BillForm(options).show();
    }

    void show() {
        query = "";
        results = null;
        showList();
    }

    private void showList() {
        a.setNavTab(2);
        a.screen("Supplier bills", a::home);
        if (a.overview == null || !a.overview.has("name")) {
            a.text("Load the company to view supplier bills.");
            a.button("Load company", this::refreshList);
            return;
        }

        List<JSONObject> bills = rows(results != null ? results : a.overview, "bills");
        long openBalance = 0;
        long shownTotal = 0;
        int openCount = 0;
        for (JSONObject bill : bills) {
            shownTotal += bill.optLong("total");
            if (!bill.optBoolean("voided") && bill.optLong("balance") > 0) {
                openBalance += bill.optLong("balance");
                openCount++;
            }
        }
        a.summaryPair("Open balance", money(openBalance), openCount + " open bill(s)",
                "Shown here", money(shownTotal), bills.size() + " bill(s)");

        EditText search = a.field("Supplier, bill number, or memo", query);
        a.button("Search all bills", () -> search(requiredText(search, "Search")));
        if (results != null) a.smallButton("Show recent", this::show);
        a.smallButton("Refresh", this::refreshList);
        JSONObject options = a.overview.optJSONObject("bill_options");
        if (options != null) a.button("+ New bill", this::newBill);
        else a.text("Read only. Enable phone entry on the server to post bills.");

        a.heading(results == null ? "Recent purchases and bills" : "Search results for: " + query);
        if (results == null) {
            a.text("Up to 50 most recently recorded purchases and bills.");
        } else if (results.optBoolean("has_more")) {
            a.text("Showing the 50 most recently recorded matches. Narrow your search to find older matches.");
        }
        if (bills.isEmpty()) a.text("No matching supplier bills.");
        for (JSONObject bill : bills) {
            long id = bill.optLong("id");
            String title = bill.optString("number") + " | " + bill.optString("supplier");
            StringBuilder detail = new StringBuilder(dates(bill));
            if (!bill.optString("memo").isEmpty()) detail.append("\n").append(bill.optString("memo"));
            detail.append("\n").append(status(bill)).append(" | Total: ").append(money(bill.optLong("total")))
                    .append(" | Balance: ").append(money(bill.optLong("balance")));
            Runnable tap = null;
            if (id > 0) tap = () -> openBill(ROOT + "/" + id);
            a.row(title, detail.toString(), tap);
        }
    }

    private void search(String term) {
        LinearLayout screen = a.body;
        a.post(ROOT + "/search", obj("query", term), response -> {
            if (a.body != screen) return;
            query = term;
            results = response;
            showList();
        });
    }

    private void refreshList() {
        LinearLayout screen = a.body;
        a.refresh(() -> {
            listNeedsRefresh = false;
            if (a.body != screen) return;
            if (results == null) showList();
            else search(query);
        });
    }

    private void backToList() {
        if (linkedBack != null) { linkedBack.run(); return; }
        showList();
        if (listNeedsRefresh) refreshList();
    }

    void openBill(String path) {
        LinearLayout screen = a.body;
        a.get(path, detail -> {
            if (a.body == screen) showDetail(path, detail);
        });
    }

    private void showDetail(String path, JSONObject detail) {
        JSONObject bill = detail.optJSONObject("summary");
        if (bill == null) {
            a.message("The server did not return a bill summary.");
            return;
        }
        a.setNavTab(2);
        a.screen(bill.optString("number", "Supplier bill"), this::backToList);
        a.summaryPair("Total", money(bill.optLong("total")), status(bill),
                "Balance", money(bill.optLong("balance")), bill.optString("supplier"));
        a.heading(bill.optString("supplier"));
        a.text(dates(bill));
        if (!bill.optString("memo").isEmpty()) a.text(bill.optString("memo"));
        a.smallButton("Reload bill", () -> openBill(path));

        List<JSONObject> lines = rows(detail, "lines");
        LinearLayout linesContent = a.collapsible("Purchase lines (" + lines.size() + ")", true);
        if (lines.isEmpty()) a.textIn(linesContent, "No separate purchase lines were recorded.");
        for (JSONObject line : lines) {
            a.rowIn(linesContent, line.optString("description"),
                    line.optString("account") + " | Before tax: " + money(line.optLong("net"))
                            + " | HST: " + money(line.optLong("hst"))
                            + " | " + line.optInt("claimable") + "% claimable", null);
        }
        if (detail.optInt("remaining_lines") > 0) {
            a.textIn(linesContent, detail.optInt("remaining_lines") + " more lines not shown.");
        }

        LinearLayout totalsContent = a.collapsible("Totals", true);
        a.rowIn(totalsContent, "Before tax", money(detail.optLong("net")), null);
        a.rowIn(totalsContent, "HST", money(detail.optLong("hst")), null);
        a.rowIn(totalsContent, "Total", money(bill.optLong("total")), null);
        a.rowIn(totalsContent, "Outstanding balance", money(bill.optLong("balance")), null);

        a.heading("Supplier payments");
        a.text("Payments recorded: " + detail.optInt("payment_count"));
        String account = detail.isNull("payment_account") ? "" : detail.optString("payment_account");
        if (!account.isEmpty() && !bill.optBoolean("voided") && bill.optLong("balance") > 0) {
            a.button("Record supplier payment", () -> paymentForm(path, detail, bill, account));
        }

        int attached = detail.optInt("receipt_count");
        LinearLayout receiptsContent = a.collapsible("Receipts (" + attached + ")", attached > 0
                || detail.optBoolean("can_attach_receipt"));
        String receiptsPath = path + "/receipts";
        int listed = 0;
        for (JSONObject receipt : rows(detail, "receipts")) {
            String name = receipt.optString("name");
            if (name.length() > 180 || !RECEIPT_NAME.matcher(name).matches()
                    || RESERVED_NAME.matcher(name.substring(0, name.indexOf('.'))).matches()) {
                continue;
            }
            String mime = name.toLowerCase(Locale.ROOT).endsWith(".png") ? "image/png" : "image/jpeg";
            String label = receipt.optString("label");
            a.rowIn(receiptsContent, "Save receipt " + (++listed) + ": " + (label.isEmpty() ? name : label), name,
                    () -> a.download(receiptsPath + "/" + name, name, mime, RECEIPT_DOWNLOAD_LIMIT));
        }
        if (attached > listed) a.textIn(receiptsContent, "Not all attachments are available to download remotely.");
        if (detail.optBoolean("can_attach_receipt") && !bill.optBoolean("voided")) {
            LinearLayout screen = a.body;
            a.textIn(receiptsContent, "Choose a PNG or JPEG up to 8 MiB and 4096 pixels per side.");
            a.buttonIn(receiptsContent, "Attach receipt", () -> a.uploadReceipt(receiptsPath, () -> {
                if (a.body == screen) openBill(path);
            }));
        }
    }

    private void paymentForm(String path, JSONObject detail, JSONObject bill, String account) {
        a.setNavTab(2);
        a.screen("Record supplier payment", () -> showDetail(path, detail));
        LinearLayout screen = a.body;
        long balance = bill.optLong("balance");
        a.heading(bill.optString("number") + " | " + bill.optString("supplier"));
        a.summaryCard("Outstanding balance", money(balance), "Payment account: " + account);
        EditText amount = a.moneyField("Amount", "");
        EditText paidOn = a.dateField("Payment date", date());
        a.button("Post payment", () -> {
            long value = cents(amount);
            if (value < 1 || value > balance) {
                throw new IllegalArgumentException("Enter a positive amount no larger than the outstanding balance.");
            }
            String day = checkedDate(paidOn, "Payment date", false);
            if (day.compareTo(bill.optString("date")) < 0) {
                throw new IllegalArgumentException("Payment date cannot be before the bill date.");
            }
            JSONObject payload = obj("expected_balance", balance,
                    "expected_payment_count", detail.optLong("payment_count"),
                    "account", account, "amount", value, "date", day);
            a.confirm("Post " + money(value) + " from " + account + " to "
                    + bill.optString("number") + "?", () -> a.post(path + "/payments", payload, response -> {
                listNeedsRefresh = true;
                if (a.body != screen) return;
                a.screen("Payment recorded", this::backToList);
                a.text(money(value) + " posted to " + bill.optString("number") + ".");
                a.button("Reload bill", () -> openBill(path));
                openBill(path);
            }));
        });
        a.protectForm();
    }

    private final class BillForm {
        private final long expectedNext;
        private final List<String> accounts = new ArrayList<>();
        private final List<LineForm> lines = new ArrayList<>();
        private List<Object> initialForm;
        private String supplier = "";
        private String selectedSupplier = "";
        private int supplierDefaultAccount;
        private String billDate = date();
        private String dueDate = "";
        private LinearLayout summaryBox;

        BillForm(JSONObject options) {
            expectedNext = options.optLong("next");
            accounts.add("Choose expense account");
            JSONArray available = options.optJSONArray("accounts");
            for (int i = 0; available != null && i < available.length(); i++) {
                String account = available.optString(i);
                if (validText(account)) accounts.add(account);
            }
            lines.add(new LineForm());
        }

        void show() {
            a.setNavTab(2);
            a.screen("New supplier bill", Bills.this::backToList);
            if (accounts.size() == 1) {
                a.text("No active expense accounts are available.");
                return;
            }
            LinearLayout screen = a.body;
            var supplierCard = a.cardContainer();
            screen.addView(supplierCard);
            EditText supplierInput = a.fieldIn(supplierCard, "Supplier", supplier);
            if (a.overview.optBoolean("entry_options")) {
                a.smallButtonIn(supplierCard, "Find saved supplier", () -> findSupplier(supplierInput));
            }
            EditText dateInput = a.dateField("Bill date", billDate);
            EditText dueInput = a.dateField("Due date (optional; blank uses supplier terms)", dueDate);
            Runnable retain = () -> {
                supplier = input(supplierInput);
                billDate = input(dateInput);
                dueDate = input(dueInput);
                for (LineForm line : lines) line.retain();
            };
            LinearLayout linesBox = new LinearLayout(a);
            linesBox.setOrientation(LinearLayout.VERTICAL);
            screen.addView(linesBox);
            for (int i = 0; i < lines.size(); i++) {
                LineForm line = lines.get(i);
                line.showIn(linesBox, i + 1, accounts, lines.size() == 1 ? null : () -> {
                    retain.run();
                    lines.remove(line);
                    show();
                });
            }
            a.text(lines.size() + " of " + MAX_LINES + " lines");
            if (lines.size() < MAX_LINES) {
                a.button("Add line", () -> {
                    retain.run();
                    LineForm line = new LineForm();
                    if (supplier.equals(selectedSupplier)) line.account = supplierDefaultAccount;
                    lines.add(line);
                    show();
                });
            }
            summaryBox = new LinearLayout(a);
            summaryBox.setOrientation(LinearLayout.VERTICAL);
            screen.addView(summaryBox);
            TextWatcher watcher = new TextWatcher() {
                @Override public void beforeTextChanged(CharSequence text, int start, int count, int after) { }
                @Override public void onTextChanged(CharSequence text, int start, int before, int count) { }
                @Override public void afterTextChanged(Editable text) { refreshSummary(); }
            };
            for (LineForm line : lines) {
                line.netInput.addTextChangedListener(watcher);
                line.hstInput.addTextChangedListener(watcher);
            }
            refreshSummary();

            a.button("Post unpaid bill", () -> {
                String vendor = requiredText(supplierInput, "Supplier");
                String day = checkedDate(dateInput, "Bill date", false);
                String due = checkedDate(dueInput, "Due date", true);
                if (!due.isEmpty() && due.compareTo(day) < 0) {
                    throw new IllegalArgumentException("Due date cannot be before the bill date.");
                }
                JSONArray payloadLines = new JSONArray();
                long net = 0;
                long total = 0;
                for (int i = 0; i < lines.size(); i++) {
                    JSONObject line = lines.get(i).payload(i + 1, accounts);
                    net += line.optLong("net");
                    total += line.optLong("net") + line.optLong("hst");
                    payloadLines.put(line);
                }
                if (net > MAX_NET) {
                    throw new IllegalArgumentException("Bill amount before tax cannot exceed " + money(MAX_NET) + ".");
                }
                JSONObject payload = obj("expected_next", expectedNext, "vendor", vendor,
                        "date", day, "due", due, "lines", payloadLines);
                if (payload.toString().getBytes(StandardCharsets.UTF_8).length > JSON_BODY_LIMIT) {
                    throw new IllegalArgumentException("This bill is too large to send. Shorten the supplier or line descriptions.");
                }
                a.confirm("Post an unpaid bill for " + vendor + " totaling " + money(total) + "?",
                        () -> a.post(ROOT, payload, response -> {
                            listNeedsRefresh = true;
                            if (a.body != screen) return;
                            a.message("Supplier bill posted.");
                            backToList();
                        }));
            });
            if (initialForm == null) initialForm = a.formValues();
            a.protectForm(initialForm);
        }

        private void findSupplier(EditText supplierInput) {
            EditText search = new EditText(a);
            search.setSingleLine(true);
            search.setHint("Supplier name");
            search.setText(input(supplierInput));
            search.setSelectAllOnFocus(true);
            new android.app.AlertDialog.Builder(a).setTitle("Find saved supplier").setView(search)
                    .setNegativeButton("Cancel", null).setPositiveButton("Search", (dialog, which) -> a.action(() -> {
                        String term = input(search);
                        if (term.getBytes(StandardCharsets.UTF_8).length > 160) {
                            throw new IllegalArgumentException("Use a shorter supplier search.");
                        }
                        a.post("/v1/company/entry-options", obj("kind", "suppliers", "query", term), result -> {
                            List<JSONObject> suppliers = rows(result, "rows");
                            if (suppliers.isEmpty()) {
                                a.message("No matching suppliers. Try another name or enter one manually.");
                                return;
                            }
                            String[] labels = suppliers.stream().map(supplier -> {
                                String category = supplier.optString("category");
                                int days = supplier.optInt("net_days", -1);
                                String terms = days < 0 ? "" : days == 0 ? "Due on receipt" : "Net " + days;
                                String details = category.isEmpty() ? terms : terms.isEmpty() ? category : category + " | " + terms;
                                return supplier.optString("name") + (details.isEmpty() ? "" : "\n" + details);
                            }).toArray(String[]::new);
                            new android.app.AlertDialog.Builder(a).setTitle("Choose supplier")
                                    .setItems(labels, (picker, index) -> {
                                        JSONObject selected = suppliers.get(index);
                                        selectedSupplier = selected.optString("name");
                                        supplierInput.setText(selectedSupplier);
                                        int account = accounts.indexOf(selected.optString("category"));
                                        supplierDefaultAccount = Math.max(0, account);
                                        if (account > 0) for (LineForm line : lines) {
                                            if (line.accountInput.getSelectedItemPosition() == 0) {
                                                line.accountInput.setSelection(account);
                                            }
                                        }
                                    }).setNegativeButton("Cancel", null).show();
                        });
                    })).show();
        }

        private void refreshSummary() {
            if (summaryBox == null) return;
            summaryBox.removeAllViews();
            long net = 0;
            long hst = 0;
            for (LineForm line : lines) {
                net += lenientCents(line.netInput);
                hst += lenientCents(line.hstInput);
            }
            a.summaryCardIn(summaryBox, "Bill total", money(net + hst),
                    "Before tax " + money(net) + " | HST " + money(hst));
        }
    }

    private final class LineForm {
        private String description = "";
        private int account;
        private String net = "";
        private String hst = "";
        private String claimable = "0";
        private EditText descriptionInput, netInput, hstInput, claimableInput;
        private Spinner accountInput;

        void showIn(LinearLayout parent, int number, List<String> accounts, Runnable remove) {
            LinearLayout card = a.cardContainer();
            LinearLayout.LayoutParams cardParams = new LinearLayout.LayoutParams(-1, -2);
            cardParams.setMargins(0, a.dp(6), 0, a.dp(10));
            parent.addView(card, cardParams);
            TextView title = new TextView(a);
            title.setText("Line " + number);
            title.setTextSize(15);
            title.setTypeface(null, Typeface.BOLD);
            LinearLayout header = new LinearLayout(a);
            header.setGravity(android.view.Gravity.CENTER_VERTICAL);
            header.addView(title, new LinearLayout.LayoutParams(0, -2, 1));
            if (remove != null) a.smallButtonIn(header, "Remove line " + number, remove);
            card.addView(header);
            descriptionInput = a.fieldIn(card, "Description", description);
            accountInput = a.choicesIn(card, "Expense account", accounts);
            accountInput.setSelection(Math.max(0, account));
            netInput = a.moneyFieldIn(card, "Before tax", net);
            hstInput = a.moneyFieldIn(card, "HST (optional; blank means zero)", hst);
            claimableInput = a.fieldIn(card, "HST claimable (%)", claimable);
            claimableInput.setRawInputType(InputType.TYPE_CLASS_NUMBER);
        }

        void retain() {
            description = input(descriptionInput);
            account = accountInput.getSelectedItemPosition();
            net = input(netInput);
            hst = input(hstInput);
            claimable = input(claimableInput);
        }

        JSONObject payload(int number, List<String> accounts) {
            String label = "Line " + number;
            String desc = requiredText(descriptionInput, label + " description");
            int selection = accountInput.getSelectedItemPosition();
            if (selection <= 0 || selection >= accounts.size()) {
                throw new IllegalArgumentException(label + ": choose an expense account.");
            }
            long beforeTax = cents(netInput);
            long tax = input(hstInput).isEmpty() ? 0 : cents(hstInput);
            if (beforeTax < 1 || beforeTax > MAX_NET) {
                throw new IllegalArgumentException(label + ": amount before tax must be positive and at most " + money(MAX_NET) + ".");
            }
            if (tax < 0 || tax > beforeTax) {
                throw new IllegalArgumentException(label + ": HST must be between zero and the amount before tax.");
            }
            String percent = input(claimableInput);
            if (!percent.matches("[0-9]{1,3}") || Integer.parseInt(percent) > 100) {
                throw new IllegalArgumentException(label + ": enter a whole claimable percentage from 0 to 100.");
            }
            return obj("description", desc, "account", accounts.get(selection), "net", beforeTax,
                    "hst", tax, "claimable", Integer.parseInt(percent));
        }
    }

    private static long lenientCents(EditText field) {
        if (field == null || input(field).isEmpty()) return 0;
        try {
            return cents(field);
        } catch (IllegalArgumentException error) {
            return 0;
        }
    }

    private static String input(EditText field) {
        return field.getText().toString().trim();
    }

    private static boolean validText(String value) {
        if (value.trim().isEmpty() || value.getBytes(StandardCharsets.UTF_8).length > 160) return false;
        for (int i = 0; i < value.length(); i++) {
            if (Character.isISOControl(value.charAt(i))) return false;
        }
        return true;
    }

    private static String requiredText(EditText field, String label) {
        String value = input(field);
        if (!validText(value)) {
            throw new IllegalArgumentException(label + " must be non-empty, at most 160 UTF-8 bytes, and contain no control characters.");
        }
        return value;
    }

    private static String checkedDate(EditText field, String label, boolean optional) {
        String value = input(field);
        if (optional && value.isEmpty()) return value;
        if (value.matches("[0-9]{4}-[0-9]{2}-[0-9]{2}")) {
            SimpleDateFormat format = new SimpleDateFormat("yyyy-MM-dd", Locale.ROOT);
            GregorianCalendar calendar = new GregorianCalendar();
            calendar.setGregorianChange(new Date(Long.MIN_VALUE));
            format.setCalendar(calendar);
            format.setLenient(false);
            if (format.parse(value, new ParsePosition(0)) != null) return value;
        }
        throw new IllegalArgumentException(label + " must be a valid date in YYYY-MM-DD format.");
    }

    private static String dates(JSONObject bill) {
        String due = bill.optString("due");
        return "Bill date: " + bill.optString("date") + " | Due: " + (due.isEmpty() ? "Not set" : due);
    }

    private static String status(JSONObject bill) {
        if (bill.optBoolean("voided")) return "Voided";
        return bill.optLong("balance") > 0 ? "Open" : "Settled";
    }
}
