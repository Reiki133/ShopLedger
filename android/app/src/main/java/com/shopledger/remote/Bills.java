package com.shopledger.remote;

import android.text.InputType;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.Spinner;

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
        a = activity;
        this.linkedBack = linkedBack;
    }

    void show() {
        query = "";
        results = null;
        showList();
    }

    private void showList() {
        a.screen("Supplier bills", a::home);
        if (a.overview == null) {
            a.text("Load the company to view supplier bills.");
            a.button("Load company", this::refreshList);
            return;
        }

        EditText search = a.field("Supplier, bill number, or memo", query);
        a.button("Search all bills", () -> search(requiredText(search, "Search")));
        if (results != null) a.button("Show recent", this::show);
        a.button("Refresh", this::refreshList);
        JSONObject options = a.overview.optJSONObject("bill_options");
        if (options != null) {
            a.button("New supplier bill", () -> new BillForm(options).show());
        }

        if (results == null) {
            a.heading("Recent purchases and bills");
            a.text("Up to 50 most recently recorded purchases and bills.");
        } else {
            a.heading("Search results for: " + query);
            if (results.optBoolean("has_more")) {
                a.text("Showing the 50 most recently recorded matches. Narrow your search to find older matches.");
            }
        }
        List<JSONObject> bills = rows(results != null ? results : a.overview, "bills");
        if (bills.isEmpty()) a.text("No matching supplier bills.");
        for (JSONObject bill : bills) {
            String title = bill.optString("number") + " | " + bill.optString("supplier");
            long id = bill.optLong("id");
            if (id > 0) a.button(title, () -> openBill(ROOT + "/" + id));
            else a.heading(title);
            if (!bill.optString("memo").isEmpty()) a.text(bill.optString("memo"));
            a.text(dates(bill));
            a.text(status(bill) + " | Total: " + money(bill.optLong("total"))
                    + " | Balance: " + money(bill.optLong("balance")));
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
        a.screen(bill.optString("number", "Supplier bill"), this::backToList);
        a.heading(bill.optString("supplier"));
        a.text(dates(bill));
        a.text(status(bill));
        if (!bill.optString("memo").isEmpty()) a.text(bill.optString("memo"));
        a.button("Reload bill", () -> openBill(path));

        a.heading("Purchase lines");
        List<JSONObject> lines = rows(detail, "lines");
        if (lines.isEmpty()) a.text("No separate purchase lines were recorded.");
        for (JSONObject line : lines) {
            a.heading(line.optString("description"));
            a.text(line.optString("account") + " | Before tax: " + money(line.optLong("net"))
                    + " | HST: " + money(line.optLong("hst"))
                    + " | " + line.optInt("claimable") + "% claimable");
        }
        if (detail.optInt("remaining_lines") > 0) {
            a.text(detail.optInt("remaining_lines") + " more lines not shown.");
        }
        a.heading("Totals");
        a.text("Before tax: " + money(detail.optLong("net")) + " | HST: " + money(detail.optLong("hst")));
        a.text("Total: " + money(bill.optLong("total")));
        a.text("Outstanding balance: " + money(bill.optLong("balance")));

        a.heading("Supplier payments");
        a.text("Payments recorded: " + detail.optInt("payment_count"));
        String account = detail.isNull("payment_account") ? "" : detail.optString("payment_account");
        if (!account.isEmpty() && !bill.optBoolean("voided") && bill.optLong("balance") > 0) {
            a.button("Record supplier payment", () -> paymentForm(path, detail, bill, account));
        }

        a.heading("Receipts");
        int attached = detail.optInt("receipt_count");
        a.text("Receipts attached: " + attached);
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
            a.button("Save receipt " + (++listed) + ": " + (label.isEmpty() ? name : label),
                    () -> a.download(receiptsPath + "/" + name, name, mime, RECEIPT_DOWNLOAD_LIMIT));
        }
        if (attached > listed) a.text("Not all attachments are available to download remotely.");
        if (detail.optBoolean("can_attach_receipt") && !bill.optBoolean("voided")) {
            LinearLayout screen = a.body;
            a.text("Choose a PNG or JPEG up to 8 MiB and 4096 pixels per side.");
            a.button("Attach receipt", () -> a.uploadReceipt(receiptsPath, () -> {
                if (a.body == screen) openBill(path);
            }));
        }
    }

    private void paymentForm(String path, JSONObject detail, JSONObject bill, String account) {
        a.screen("Record supplier payment", () -> showDetail(path, detail));
        LinearLayout screen = a.body;
        long balance = bill.optLong("balance");
        a.heading(bill.optString("number") + " | " + bill.optString("supplier"));
        a.text("Outstanding balance: " + money(balance));
        a.text("Payment account: " + account);
        EditText amount = decimal("Amount", "");
        EditText paidOn = a.field("Payment date (YYYY-MM-DD)", date());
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
        private String billDate = date();
        private String dueDate = "";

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
            a.screen("New supplier bill", Bills.this::backToList);
            if (accounts.size() == 1) {
                a.text("No active expense accounts are available.");
                return;
            }
            LinearLayout screen = a.body;
            EditText supplierInput = a.field("Supplier", supplier);
            EditText dateInput = a.field("Bill date (YYYY-MM-DD)", billDate);
            EditText dueInput = a.field("Due date (optional; blank uses supplier terms)", dueDate);
            Runnable retain = () -> {
                supplier = input(supplierInput);
                billDate = input(dateInput);
                dueDate = input(dueInput);
                for (LineForm line : lines) line.retain();
            };
            for (int i = 0; i < lines.size(); i++) {
                LineForm line = lines.get(i);
                line.show(i + 1, accounts);
                if (lines.size() > 1) {
                    a.button("Remove line " + (i + 1), () -> {
                        retain.run();
                        lines.remove(line);
                        show();
                    });
                }
            }
            if (lines.size() < MAX_LINES) {
                a.button("Add bill line", () -> {
                    retain.run();
                    lines.add(new LineForm());
                    show();
                });
            }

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
    }

    private final class LineForm {
        private String description = "";
        private int account;
        private String net = "";
        private String hst = "";
        private String claimable = "0";
        private EditText descriptionInput, netInput, hstInput, claimableInput;
        private Spinner accountInput;

        void show(int number, List<String> accounts) {
            a.heading("Line " + number);
            descriptionInput = a.field("Description", description);
            accountInput = a.choices("Expense account", accounts);
            accountInput.setSelection(Math.max(0, account));
            netInput = decimal("Before tax", net);
            hstInput = decimal("HST (optional; blank means zero)", hst);
            claimableInput = a.field("HST claimable (%)", claimable);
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

    private EditText decimal(String label, String initial) {
        EditText field = a.field(label, initial);
        field.setRawInputType(InputType.TYPE_CLASS_NUMBER | InputType.TYPE_NUMBER_FLAG_DECIMAL);
        return field;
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
