package com.shopledger.remote;

import android.app.AlertDialog;
import android.graphics.Typeface;
import android.text.Editable;
import android.text.InputType;
import android.text.TextWatcher;
import android.view.Gravity;
import android.view.View;
import android.widget.AdapterView;
import android.widget.ArrayAdapter;
import android.widget.CheckBox;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ListView;
import android.widget.Spinner;
import android.widget.TextView;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.math.BigDecimal;
import java.math.BigInteger;
import java.nio.charset.StandardCharsets;
import java.text.SimpleDateFormat;
import java.time.LocalDate;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.GregorianCalendar;
import java.util.List;
import java.util.Locale;
import java.util.TimeZone;
import java.util.function.Consumer;
import java.util.function.Function;

import static com.shopledger.remote.MainActivity.cents;
import static com.shopledger.remote.MainActivity.date;
import static com.shopledger.remote.MainActivity.money;
import static com.shopledger.remote.MainActivity.obj;
import static com.shopledger.remote.MainActivity.rows;

final class Documents {
    private static final String COMPANY = "/v1/company";
    private static final String DOCUMENTS = COMPANY + "/documents";
    private static final String ENTRY_OPTIONS = COMPANY + "/entry-options";
    private static final int PDF_LIMIT = 16 * 1024 * 1024;
    private static final int LEGACY_LINE_LIMIT = 6;
    private static final int ENTRY_LINE_LIMIT = 50;
    private static final long PRICE_LIMIT = 100_000_000L;
    private static final long GROSS_LIMIT = 100_000_000_000L;
    private static final long HOURS_LIMIT = 1_000_000L;
    private static final List<String> CATEGORIES = Arrays.asList("Labour", "Parts", "Fees");
    private static final List<String> METHODS = Arrays.asList("Cash", "Cheque", "Credit card", "Debit", "E-transfer");

    private final MainActivity host;
    private final Runnable linkedBack;
    private String query = "";
    private JSONObject results;
    private boolean listDirty;
    private int viewVersion;
    private int readVersion;

    Documents(MainActivity host) {
        this(host, null);
    }

    Documents(MainActivity host, Runnable linkedBack) {
        this.host = host;
        this.linkedBack = linkedBack;
    }

    void show() {
        host.setNavTab(1);
        screen("Documents", () -> {
            viewVersion++;
            host.home();
        });
        if (host.overview == null || !host.overview.has("name")) {
            host.text("Load the company to view documents.");
            host.button("Load company", this::refreshList);
            return;
        }
        List<JSONObject> documents = rows(results == null ? overview() : results, "documents");
        long shownTotal = 0;
        long openTotal = 0;
        int openCount = 0;
        for (JSONObject summary : documents) {
            shownTotal += summary.optLong("total");
            if (!summary.isNull("due") && summary.optLong("due") > 0) {
                openTotal += Math.max(0, summary.optLong("due"));
                openCount++;
            }
        }
        host.summaryPair("Open receivables", money(openTotal), openCount + " open document(s)",
                "Shown here", money(shownTotal), documents.size() + " document(s)");
        JSONObject options = invoiceOptions();
        if (options != null) {
            host.button("+ New invoice", this::newInvoice);
            var create = host.collapsible("Other document actions", false);
            host.rowIn(create, "New invoice draft", "Save without posting", () -> createDocument(options, true, false));
            host.rowIn(create, "New estimate", "Prepare a quote", () -> createDocument(options, false, true));
            host.rowIn(create, "Add customer and vehicle", "Create a billing record", () -> createCustomer(options));
        } else {
            host.text("Read only. Enable phone entry on the server to create documents.");
        }
        EditText search = host.field("Customer or document number", query);
        host.button("Search all documents", () -> runSearch(checked(search, "Search", 160, true)));
        if (results != null) {
            host.smallButton("Show recent documents", () -> {
                query = "";
                results = null;
                show();
                refreshList();
            });
        }
        host.smallButton("Refresh documents and customer options", this::refreshList);

        host.heading(results == null ? "Recent documents" : "Results for " + query);
        if (documents.isEmpty()) {
            host.text(results == null ? "No recent documents." : "No matching documents.");
        }
        for (JSONObject summary : documents) {
            String number = summary.optString("number", "Document");
            String detail = summary.optString("customer") + " | " + summary.optString("date")
                    + " | " + summary.optString("status");
            String totals = "Total: " + money(summary.optLong("total"));
            if (!summary.isNull("due")) totals += " | Balance: " + money(summary.optLong("due"));
            if (summary.optLong("id") > 0) {
                host.row(number, detail + " | " + totals, () -> open(summary.optLong("id"), summary));
            } else {
                host.row(number, detail + " | " + totals, null);
            }
        }
        if (results != null && results.optBoolean("has_more")) {
            host.text("Only the first 50 matches are shown. Refine your search for more specific results.");
        }
    }

    private void runSearch(String term) {
        ScreenRequest request = new ScreenRequest(true);
        host.post(DOCUMENTS + "/search", obj("query", term), reply -> {
            if (!request.current()) return;
            query = term;
            results = reply;
            show();
        });
    }

    private void refreshList() {
        ScreenRequest request = new ScreenRequest(true);
        host.refresh(() -> {
            if (!request.current()) return;
            listDirty = false;
            if (query.isEmpty()) show();
            else runSearch(query);
        });
    }

    private void backToList() {
        if (linkedBack != null) { linkedBack.run(); return; }
        show();
        if (listDirty) refreshList();
    }

    void open(long id, JSONObject summary) {
        host.setNavTab(1);
        ScreenRequest request = new ScreenRequest(true);
        host.get(documentPath(id), detail -> {
            if (request.current()) showDetail(id, detail, summary);
        });
    }

    private void showDetail(long id, JSONObject detail, JSONObject summary) {
        host.setNavTab(1);
        String number = detail.optString("number", "Document");
        String documentDate = detail.optString("date");
        String draft = token(detail, "draft_token");
        String conversion = token(detail, "conversion_token");
        String correction = token(detail, "correction_token");
        List<JSONObject> lines = rows(detail, "lines");
        int remaining = detail.optInt("remaining_lines");
        Runnable back = () -> showDetail(id, detail, summary);
        screen(number, Documents.this::backToList);
        String status = detail.optString("status");
        String customer = detail.optString("customer");
        long total = detail.optLong("total");
        long balance = detail.optLong("balance");
        host.summaryPair("Total", money(total), status,
                "Balance", balance > 0 ? money(balance) : money(0), customer);
        host.heading(customer);
        showValue("Vehicle", detail.optString("vehicle"));
        showValue("Date", documentDate);
        showValue("Status", status);
        showValue("Due date", detail.optString("due_date"));
        showValue("Valid through", token(detail, "valid_until"));
        host.text("Total: " + money(total));
        if (!detail.isNull("balance")) host.text("Balance due: " + money(balance));
        String fileName = number.replaceAll("[^A-Za-z0-9._-]", "_");
        host.button("Save PDF", () -> host.download(documentPath(id) + "/pdf",
                (fileName.isEmpty() ? "document" : fileName) + ".pdf", "application/pdf", PDF_LIMIT));
        host.button("Reload document", () -> open(id, summary));
        if (overview().optBoolean("mobile_workspaces")) {
            host.button("Document activity", () -> new Workspaces(host).open("document-activity-" + id, back));
            if (!detail.isNull("balance")) {
                host.button("Payment history", () -> new Workspaces(host).open("document-payments-" + id, back));
            }
        }

        if (overview().optBoolean("allow_payments") && detail.optLong("balance") > 0) {
            // The payment count is only returned by the list/search endpoints.
            if (summary != null && !summary.isNull("payment_count")
                    && summary.optLong("due") == detail.optLong("balance")) {
                host.button("Record payment", () -> recordPayment(id, detail, summary, back));
            } else {
                host.text("Refresh the document list before recording a payment.");
                host.button("Refresh document list", () -> {
                    show();
                    refreshList();
                });
            }
        }
        if (!conversion.isEmpty()) {
            host.button("Convert estimate to invoice", () -> {
                String today = date();
                host.confirm("Post an invoice from " + number + " dated " + today
                                + " using the customer's payment terms?",
                        () -> write(documentPath(id) + "/convert", obj("fingerprint", conversion,
                                "date", today), "Estimate converted to an invoice.", () -> open(id, null)));
            });
        }
        if (!draft.isEmpty()) {
            host.button("Post draft as invoice", () -> host.confirm("Post " + number
                            + " as an invoice using its saved date (" + documentDate + ") and terms?",
                    () -> write(documentPath(id) + "/post-draft", obj("fingerprint", draft,
                            "date", documentDate), "Draft posted as an invoice.", () -> open(id, null))));
        }

        host.heading("Lines");
        LinearLayout linesContent = host.collapsible("Lines (" + lines.size() + ")", true);
        if (lines.isEmpty()) host.textIn(linesContent, "No lines.");
        for (int i = 0; i < lines.size(); i++) {
            int index = i;
            JSONObject line = lines.get(i);
            host.textIn(linesContent, (i + 1) + ". " + line.optString("description"));
            host.textIn(linesContent, line.optLong("quantity") + " x " + money(line.optLong("price"))
                    + " = " + money(line.optLong("amount")) + (line.optBoolean("taxable") ? " + HST" : ""));
            if (!line.isNull("category")) {
                String caption = line.optString("category");
                if (line.optLong("hours") > 0) caption += " | " + decimal(line.optLong("hours")) + " h/unit";
                if (!token(line, "employee").isEmpty()) caption += " | " + line.optString("employee");
                if (!token(line, "package_name").isEmpty()) caption += " | " + line.optString("package_name");
                if (!caption.isEmpty()) host.textIn(linesContent, caption);
            }
            if (!draft.isEmpty()) {
                host.buttonIn(linesContent, "Edit line " + (i + 1), () -> draftLine(id, detail, index, line, back));
                if (lines.size() > 1) {
                    host.buttonIn(linesContent, "Remove line " + (i + 1), () -> host.confirm("Remove \""
                                    + line.optString("description") + "\" from the draft?",
                            () -> write(documentPath(id) + "/draft-line/" + index + "/remove",
                                    obj("fingerprint", draft, "date", documentDate),
                                    "Draft line removed. No journal entry posted.", () -> open(id, null))));
                }
            }
        }
        if (remaining > 0) host.textIn(linesContent, remaining + " more lines not shown. Export the PDF to see the full document.");
        int draftLimit = overview().optBoolean("entry_options") ? ENTRY_LINE_LIMIT : LEGACY_LINE_LIMIT;
        if (!draft.isEmpty() && remaining == 0 && lines.size() < draftLimit) {
            host.buttonIn(linesContent, "Add draft line", () -> draftLine(id, detail, lines.size(), null, back));
        }

        LinearLayout totalsContent = host.collapsible("Totals", false);
        host.rowIn(totalsContent, "Subtotal after discount", money(detail.optLong("subtotal")), null);
        if (detail.optLong("discount") != 0) host.rowIn(totalsContent, "Discount included", money(detail.optLong("discount")), null);
        host.rowIn(totalsContent, "HST", money(detail.optLong("tax")), null);
        host.rowIn(totalsContent, "Total", money(total), null);
        if (!correction.isEmpty() && !lines.isEmpty()) {
            host.buttonIn(totalsContent, "Correct a line price", () -> correctPrice(id, correction, lines, back));
        }
    }

    private void recordPayment(long id, JSONObject detail, JSONObject summary, Runnable back) {
        long expectedDue = summary.optLong("due");
        long expectedCount = summary.optLong("payment_count");
        screen("Record payment", back);
        host.setNavTab(1);
        host.heading(detail.optString("number"));
        host.summaryCard("Balance due", money(expectedDue), "The payment must be positive and no larger than the balance due.");
        EditText amount = host.moneyField("Payment amount", decimal(expectedDue));
        EditText paymentDate = host.dateField("Payment date", date());
        Spinner method = host.choices("Payment method", METHODS);
        EditText reference = host.field("Reference (optional)", "");
        host.button("Post payment", () -> {
            long value = cents(amount);
            require(value > 0 && value <= expectedDue, "Enter a positive payment up to the balance due.");
            String day = checkedDate(paymentDate, "Payment date", false);
            require(day.compareTo(detail.optString("date")) >= 0, "Payment date cannot precede the invoice date.");
            String selectedMethod = selected(method);
            JSONObject request = obj("invoice", id, "expected_due", expectedDue,
                    "expected_payment_count", expectedCount, "amount", value, "date", day,
                    "method", selectedMethod, "reference", checked(reference, "Reference", 200, false));
            host.confirm("Post a " + money(value) + " " + selectedMethod + " payment dated " + day + "?",
                    () -> write(COMPANY + "/payments", request, "Payment posted.", Documents.this::backToList));
        });
        host.protectForm();
    }

    private void createCustomer(JSONObject options) {
        screen("Add customer and vehicle", Documents.this::backToList);
        host.setNavTab(1);
        EditText name = host.field("Customer name", "");
        EditText phone = host.field("Phone (optional)", "");
        EditText email = host.field("Email (optional)", "");
        EditText vehicle = host.field("Vehicle name", "");
        EditText plate = host.field("Plate (optional)", "");
        host.button("Save customer and vehicle", () -> {
            JSONObject request = obj("expected_next", options.optLong("next"),
                    "name", checked(name, "Customer name", 160, true),
                    "phone", checked(phone, "Phone", 64, false),
                    "email", checked(email, "Email", 254, false),
                    "vehicle", checked(vehicle, "Vehicle name", 160, true),
                    "plate", checked(plate, "Plate", 32, false));
            write(COMPANY + "/customers", request, "Customer and vehicle saved.", Documents.this::backToList);
        });
        host.protectForm();
    }

    void newInvoice() {
        JSONObject options = invoiceOptions();
        if (options == null) throw new IllegalArgumentException("Invoice entry is disabled on the host.");
        createDocument(options, false, false);
    }

    private void createDocument(JSONObject options, boolean draft, boolean estimate) {
        new DocumentForm(options, draft, estimate).show();
    }

    private void draftLine(long id, JSONObject detail, int index, JSONObject line, Runnable back) {
        host.setNavTab(1);
        boolean append = line == null;
        screen(append ? "Add draft line" : "Edit draft line " + (index + 1), back);
        LineFields fields = new LineFields(line, append);
        JSONObject attributes = append ? new JSONObject() : line;
        DraftLineExtras extras = overview().optBoolean("entry_options") && detail.optLong("customer_id") > 0
                ? new DraftLineExtras(fields, detail, attributes, append) : null;
        host.button("Save draft line", () -> {
            String description = fields.description();
            int quantity = quantity(fields.quantity);
            long price = unitPrice(fields.price);
            boolean taxable = fields.taxable.isChecked();
            JSONObject request = obj("fingerprint", token(detail, "draft_token"), "date", detail.optString("date"),
                    "index", index, "description", description, "quantity", quantity,
                    "price", price, "taxable", taxable,
                    "append_category", append ? selected(fields.category) : JSONObject.NULL);
            boolean extraChanged = extras != null && extras.apply(request);
            require(append || extraChanged || !description.equals(line.optString("description"))
                    || quantity != line.optLong("quantity") || price != line.optLong("price")
                    || taxable != line.optBoolean("taxable"), "Change a line field before saving.");
            write(documentPath(id) + "/draft-line", request,
                    "Draft line saved. No journal entry posted.", () -> open(id, null));
        });
        host.protectForm();
    }

    private final class DraftLineExtras {
        private final JSONObject original;
        private final EditText hours, employeeMarker, vehicleMarker;
        private String employee;
        private boolean clearVehicle;
        private JSONObject vehicle;

        DraftLineExtras(LineFields fields, JSONObject detail, JSONObject attributes, boolean append) {
            original = attributes;
            employee = token(original, "employee");
            LinearLayout extras = host.collapsible("Labour & line vehicle", false);
            long billed = original.optLong("hours");
            hours = host.moneyFieldIn(extras, "Labour hours per unit", billed == 0 ? "" : decimal(billed));
            TextView employeeView = new TextView(host);
            employeeView.setText(employeeCaption(employee));
            extras.addView(employeeView);
            employeeMarker = formMarker(extras);
            employeeMarker.setText(employee);
            host.smallButtonIn(extras, "Assign employee", () -> {
                ScreenRequest request = new ScreenRequest(false);
                host.post(ENTRY_OPTIONS, obj("kind", "metadata", "date", detail.optString("date")), metadata -> {
                    if (!request.current()) return;
                    pickEmployee(metadata, employee, choice -> {
                        employee = choice;
                        employeeMarker.setText(choice);
                        employeeView.setText(employeeCaption(choice));
                    });
                });
            });
            TextView vehicleView = new TextView(host);
            vehicleView.setText(original.isNull("vehicle") ? "Vehicle: document default"
                    : "Vehicle: saved override (" + (original.optInt("vehicle") + 1) + ")");
            extras.addView(vehicleView);
            vehicleMarker = formMarker(extras);
            long customer = detail.optLong("customer_id");
            host.smallButtonIn(extras, "Choose line vehicle", () -> lookup("Choose line vehicle", "Vehicle or plate",
                    "customer-vehicles", "", customer, option -> option.optString("label"), choice -> {
                        require(choice.optLong("customer") == customer, "Choose a vehicle belonging to this customer.");
                        vehicle = choice;
                        clearVehicle = false;
                        vehicleMarker.setText(choice.optInt("index") == original.optInt("vehicle", -1)
                                && token(choice, "fingerprint").equals(token(original, "vehicle_fingerprint")) ? ""
                                : choice.optInt("index") + ":" + token(choice, "fingerprint"));
                        vehicleView.setText("Vehicle: " + choice.optString("label"));
                    }));
            host.smallButtonIn(extras, "Use document vehicle", () -> {
                vehicle = null;
                clearVehicle = !original.isNull("vehicle");
                vehicleMarker.setText(clearVehicle ? "document default" : "");
                vehicleView.setText("Vehicle: document default");
            });
            if (append) host.smallButton("Fill from saved item", () -> lookup("Choose saved item", "Description or category",
                    "items", "", 0, Documents::itemLabel, item -> {
                        fields.description.setText(item.optString("description"));
                        fields.category.setSelection(Math.max(0, CATEGORIES.indexOf(item.optString("category"))));
                        fields.price.setText(decimal(item.optLong("price")));
                        fields.taxable.setChecked(item.optBoolean("taxable"));
                        long itemHours = item.optLong("hours");
                        hours.setText(itemHours == 0 ? "" : decimal(itemHours));
                    }));
        }

        boolean apply(JSONObject payload) {
            boolean changed = false;
            long value = checkedHours(hours);
            if (value != original.optLong("hours")) {
                put(payload, "hours", value);
                changed = true;
            }
            if (!employee.equals(token(original, "employee"))) {
                put(payload, "employee", employee);
                changed = true;
            }
            if (clearVehicle) {
                put(payload, "clear_vehicle", true);
                changed = true;
            } else if (vehicle != null && !input(vehicleMarker).isEmpty()) {
                put(payload, "vehicle", vehicle.optInt("index"));
                put(payload, "vehicle_fingerprint", vehicle.optString("fingerprint"));
                changed = true;
            }
            return changed;
        }
    }

    private void correctPrice(long id, String fingerprint, List<JSONObject> lines, Runnable back) {
        host.setNavTab(1);
        screen("Correct a line price", back);
        host.text("Posts a credit memo and a replacement. The original stays in history.");
        List<String> labels = new ArrayList<>();
        labels.add("Choose a line");
        for (int i = 0; i < lines.size(); i++) {
            JSONObject line = lines.get(i);
            labels.add((i + 1) + ". " + line.optString("description") + " (" + money(line.optLong("price")) + ")");
        }
        Spinner choice = host.choices("Invoice line", labels);
        EditText price = host.moneyField("New unit price", "");
        EditText reason = host.field("Reason (required)", "");
        host.button("Post correction", () -> {
            int index = choice.getSelectedItemPosition() - 1;
            require(index >= 0 && index < lines.size(), "Choose an invoice line.");
            long value = unitPrice(price);
            require(value != lines.get(index).optLong("price"), "Enter a unit price different from the current price.");
            String day = date();
            JSONObject request = obj("fingerprint", fingerprint, "line", index, "price", value,
                    "date", day, "reason", checked(reason, "Reason", 240, true));
            host.confirm("Post this correction dated " + day + " with a new unit price of " + money(value) + "?",
                    () -> write(documentPath(id) + "/correct-price", request, "Invoice correction posted.",
                            () -> open(id, null)));
        });
        host.protectForm();
    }

    private void write(String path, JSONObject payload, String notice, Runnable done) {
        ScreenRequest request = new ScreenRequest(false);
        host.post(path, payload, reply -> {
            listDirty = true;
            if (!request.current()) return;
            host.message(notice);
            done.run();
        });
    }

    private void screen(String title, Runnable back) {
        viewVersion++;
        host.screen(title, back);
    }

    private final class ScreenRequest {
        private final int view = viewVersion;
        private final LinearLayout body = host.body;
        private final int read;

        ScreenRequest(boolean latestReadOnly) {
            read = latestReadOnly ? ++readVersion : -1;
        }

        boolean current() {
            return view == viewVersion && body == host.body && (read == -1 || read == readVersion);
        }
    }

    private JSONObject overview() {
        return host.overview == null ? new JSONObject() : host.overview;
    }

    private JSONObject invoiceOptions() {
        return overview().optJSONObject("invoice_options");
    }

    private void showValue(String label, String value) {
        if (!value.isEmpty()) host.text(label + ": " + value);
    }

    private static String documentPath(long id) {
        return DOCUMENTS + "/" + id;
    }

    private static String token(JSONObject object, String key) {
        return object.isNull(key) ? "" : object.optString(key);
    }

    private static String decimal(long value) {
        return BigDecimal.valueOf(value, 2).toPlainString();
    }

    private static long unitPrice(EditText field) {
        long value = cents(field);
        require(value >= 0 && value <= PRICE_LIMIT, "Unit price must be between " + money(0)
                + " and " + money(PRICE_LIMIT) + ".");
        return value;
    }

    private static String selected(Spinner spinner) {
        Object item = spinner.getSelectedItem();
        require(item != null, "Choose an option.");
        return item.toString();
    }

    private static String checked(EditText field, String label, int limit, boolean required) {
        String raw = field.getText().toString();
        for (int i = 0; i < raw.length(); i++) {
            require(!Character.isISOControl(raw.charAt(i)), label + " must be on one line without control characters.");
        }
        String value = raw.trim();
        require(!required || !value.isEmpty(), label + " is required.");
        require(value.getBytes(StandardCharsets.UTF_8).length <= limit, label + " is too long (max " + limit + " UTF-8 bytes).");
        return value;
    }

    private static String checkedDate(EditText field, String label, boolean optional) {
        String value = field.getText().toString().trim();
        if (optional && value.isEmpty()) return value;
        require(value.matches("[0-9]{4}-[0-9]{2}-[0-9]{2}"), label + " must be YYYY-MM-DD.");
        TimeZone utc = TimeZone.getTimeZone("UTC");
        GregorianCalendar calendar = new GregorianCalendar(utc, Locale.ROOT);
        calendar.setGregorianChange(new java.util.Date(Long.MIN_VALUE));
        SimpleDateFormat format = new SimpleDateFormat("yyyy-MM-dd", Locale.ROOT);
        format.setCalendar(calendar);
        format.setLenient(false);
        try {
            format.parse(value);
        } catch (java.text.ParseException e) {
            throw new IllegalArgumentException(label + " is not a valid calendar date.");
        }
        return value;
    }

    private static void require(boolean condition, String message) {
        if (!condition) throw new IllegalArgumentException(message);
    }

    private static String input(EditText field) {
        return field.getText().toString().trim();
    }

    private void lookup(String title, String hint, String kind, String query, long customer,
                        Function<JSONObject, String> label, Consumer<JSONObject> choose) {
        lookup(title, hint, kind, query, customer, Function.identity(), label, choose);
    }

    private void lookup(String title, String hint, String kind, String query, long customer,
                        Function<List<JSONObject>, List<JSONObject>> project,
                        Function<JSONObject, String> label, Consumer<JSONObject> choose) {
        LinearLayout fields = vertical();
        fields.setPadding(host.dp(24), 0, host.dp(24), 0);
        EditText search = host.fieldIn(fields, hint, query);
        search.setHint("Type to filter");
        TextView status = new TextView(host);
        fields.addView(status);
        ListView results = new ListView(host);
        int height = Math.min(host.dp(280), host.getResources().getDisplayMetrics().heightPixels / 3);
        fields.addView(results, new LinearLayout.LayoutParams(-1, height));
        AlertDialog dialog = new AlertDialog.Builder(host).setTitle(title).setView(fields)
                .setNegativeButton("Cancel", null).create();
        fields.setFocusableInTouchMode(true);
        fields.requestFocus();
        dialog.show();
        dialog.getWindow().setSoftInputMode(android.view.WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN
                | android.view.WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);
        ScreenRequest screen = new ScreenRequest(false);
        class Filter implements Runnable {
            boolean loading;

            void changed() {
                results.setAdapter(null);
                status.setText("Finding matches...");
                search.removeCallbacks(this);
                search.postDelayed(this, 250);
            }

            @Override public void run() {
                if (loading || !dialog.isShowing() || !screen.current()) return;
                String term;
                try { term = checked(search, "Search", 160, false); }
                catch (IllegalArgumentException error) { status.setText(error.getMessage()); return; }
                JSONObject request = obj("kind", kind, "query", term);
                if (customer > 0) put(request, "customer", customer);
                loading = true;
                status.setText("Finding matches...");
                host.lookupEntry(request, reply -> {
                    loading = false;
                    if (!dialog.isShowing() || !screen.current()) return;
                    if (!term.equals(input(search))) { changed(); return; }
                    List<JSONObject> matches = project.apply(rows(reply, "rows"));
                    status.setText(matches.isEmpty() ? "No matches" : "Tap a result to select it");
                    results.setAdapter(new ArrayAdapter<>(host, android.R.layout.simple_list_item_1,
                            matches.stream().map(label).toArray(String[]::new)));
                    results.setOnItemClickListener((list, row, index, id) -> {
                        dialog.dismiss();
                        host.action(() -> choose.accept(matches.get(index)));
                    });
                }, expired -> {
                    loading = false;
                    if (!dialog.isShowing() || !screen.current()) return;
                    if (expired) dialog.dismiss();
                    else if (!term.equals(input(search))) changed();
                    else status.setText("Couldn't load results. Edit the search to retry.");
                });
            }
        }
        Filter filter = new Filter();
        watch(filter::changed, search);
        dialog.setOnDismissListener(closed -> search.removeCallbacks(filter));
        filter.run();
    }

    private LinearLayout vertical() {
        LinearLayout content = new LinearLayout(host);
        content.setOrientation(LinearLayout.VERTICAL);
        return content;
    }

    private EditText formMarker(LinearLayout parent) {
        // Pickers live in dialogs; register their values for the Activity's discard guard.
        EditText marker = new EditText(host);
        marker.setVisibility(View.GONE);
        parent.addView(marker);
        return marker;
    }

    private static void put(JSONObject object, String key, Object value) {
        try { object.put(key, value); }
        catch (JSONException error) { throw new IllegalArgumentException("Invalid " + key + "."); }
    }

    private static void watch(Runnable changed, EditText... fields) {
        TextWatcher watcher = new TextWatcher() {
            @Override public void beforeTextChanged(CharSequence text, int start, int count, int after) { }
            @Override public void onTextChanged(CharSequence text, int start, int before, int count) { }
            @Override public void afterTextChanged(Editable text) { changed.run(); }
        };
        for (EditText field : fields) field.addTextChangedListener(watcher);
    }

    private static void watch(Spinner spinner, Runnable changed) {
        spinner.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener() {
            @Override public void onItemSelected(AdapterView<?> parent, View view, int position, long id) { changed.run(); }
            @Override public void onNothingSelected(AdapterView<?> parent) { }
        });
    }

    private static int quantity(EditText input) {
        String value = input(input);
        require(value.matches("[0-9]{1,5}"), "Quantity must be a whole number from 1 to 10,000.");
        int parsed = Integer.parseInt(value);
        require(parsed >= 1 && parsed <= 10_000, "Quantity must be between 1 and 10,000.");
        return parsed;
    }

    private static long optionalMoney(EditText field) { return input(field).isEmpty() ? 0 : cents(field); }

    private static long checkedHours(EditText field) {
        long hours = optionalMoney(field);
        require(hours >= 0 && hours <= HOURS_LIMIT, "Labour hours must be between 0 and 10,000 per unit.");
        return hours;
    }

    private static String itemLabel(JSONObject item) {
        return item.optString("description") + "\n" + item.optString("category") + "  |  " + money(item.optLong("price"));
    }

    private static String employeeCaption(String employee) {
        return "Employee: " + (employee.isEmpty() ? "unassigned" : employee);
    }

    private void pickEmployee(JSONObject metadata, String current, Consumer<String> selected) {
        JSONArray saved = metadata.optJSONArray("employees");
        List<String> employees = new ArrayList<>();
        employees.add("Unassigned");
        if (saved != null) for (int i = 0; i < saved.length(); i++) employees.add(saved.optString(i));
        require(employees.size() > 1 || !current.isEmpty(), "No saved employees are available.");
        new AlertDialog.Builder(host).setTitle("Assign employee")
                .setItems(employees.toArray(new String[0]), (dialog, which) ->
                        host.action(() -> selected.accept(which == 0 ? "" : employees.get(which))))
                .setNegativeButton("Cancel", null).show();
    }

    private final class DocumentForm {
        private final JSONObject options;
        private final boolean draft;
        private final boolean estimate;
        private final boolean modern = overview().optBoolean("entry_options");
        private final int lineLimit = modern ? ENTRY_LINE_LIMIT : LEGACY_LINE_LIMIT;
        private final List<EntryLine> lines = new ArrayList<>();
        private long expectedNext;
        private long customerId;
        private JSONObject customerVehicle;
        private JSONObject metadata = new JSONObject();
        private String metadataDate = "";
        private EditText documentDate, due, validUntil, mileage, note, discount, target, customerMarker;
        private LinearLayout linesBox;
        private TextView customerView, vehicleView, summaryView, lineCount, validityHint;

        DocumentForm(JSONObject options, boolean draft, boolean estimate) {
            this.options = options;
            this.draft = draft;
            this.estimate = estimate;
            this.expectedNext = options.optLong("next");
        }

        void show() {
            host.setNavTab(1);
            screen(estimate ? "New estimate" : draft ? "New invoice draft" : "New invoice", Documents.this::backToList);
            LinearLayout customerBox = host.cardContainer();
            host.body.addView(customerBox);
            host.headingIn(customerBox, "Customer");
            customerView = new TextView(host);
            customerView.setTextSize(16);
            customerView.setText("No customer selected");
            customerBox.addView(customerView);
            customerMarker = formMarker(customerBox);
            host.smallButtonIn(customerBox, "Choose customer \u25be", this::chooseCustomer);
            host.headingIn(customerBox, "Vehicle");
            vehicleView = new TextView(host);
            vehicleView.setTextSize(16);
            vehicleView.setText("Select a customer first");
            customerBox.addView(vehicleView);
            host.smallButtonIn(customerBox, "Choose vehicle \u25be", this::chooseVehicle);
            if (rows(options, "vehicles").isEmpty()) {
                host.textIn(customerBox, "Need a new customer or vehicle? Add it from the Documents list first.");
            }

            LinearLayout details = host.collapsible("Dates & document details", false);
            documentDate = host.dateFieldIn(details, "Document date", date());
            if (!estimate) due = host.dateFieldIn(details, "Due date (blank for customer terms)", "");
            if (modern) {
                mileage = host.fieldIn(details, "Odometer reading (optional)", "");
                if (estimate) {
                    validUntil = host.dateFieldIn(details, "Valid through (blank for shop default)", "");
                    validityHint = new TextView(host);
                    details.addView(validityHint);
                }
            } else if (estimate) host.textIn(details, "The shop's default estimate validity is used.");

            host.heading("Line items");
            lineCount = new TextView(host);
            host.body.addView(lineCount);
            LinearLayout actions = vertical();
            host.body.addView(actions);
            actionPair(actions, "+ Manual line", () -> addManual(false), "+ Labour", () -> addManual(true));
            if (modern) actionPair(actions, "+ Saved item \u25be", this::chooseItem, "+ Service package \u25be", this::choosePackage);
            linesBox = vertical();
            host.body.addView(linesBox);

            if (modern) {
                LinearLayout priceBox = host.cardContainer();
                host.body.addView(priceBox);
                host.headingIn(priceBox, "Discount & target total");
                discount = host.moneyFieldIn(priceBox, "Discount before tax", "");
                target = host.moneyFieldIn(priceBox, "Target total including tax (optional)", "");
                host.smallButtonIn(priceBox, "Fill blank price", this::fillBlank);
                host.textIn(priceBox, "Leave one taxable line with quantity 1 unpriced to calculate its price.");
                LinearLayout noteBox = host.collapsible("Customer note & saved messages", false);
                note = host.fieldIn(noteBox, "Note printed on the document", "");
                note.setSingleLine(false);
                note.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_MULTI_LINE | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES);
                note.setMinLines(2);
                host.smallButtonIn(noteBox, "Insert saved message", this::chooseMessage);
            }

            LinearLayout summary = host.cardContainer();
            host.body.addView(summary);
            host.headingIn(summary, "Totals");
            summaryView = new TextView(host);
            summaryView.setTextSize(16);
            summary.addView(summaryView);
            if (modern) host.smallButtonIn(summary, "Update tax for document date", () ->
                    refreshMetadata(checkedDate(documentDate, "Document date", false), null));
            host.button(estimate ? "Save estimate" : draft ? "Save draft" : "Post invoice", () -> submit(draft));
            if (!estimate && !draft) host.smallButton("Save without posting", () -> submit(true));
            if (draft) host.text("Saving a draft does not post a journal entry.");
            if (modern) host.smallButton("Refresh host entry state", this::refreshEntryState);

            addManual(false);
            watch(this::updateSummary, documentDate);
            if (modern) watch(this::updateSummary, discount, target);
            host.protectForm();
            if (modern) refreshMetadata(input(documentDate), null);
        }

        private void actionPair(LinearLayout parent, String first, Runnable a, String second, Runnable b) {
            LinearLayout row = new LinearLayout(host);
            parent.addView(row);
            for (int i = 0; i < 2; i++) {
                LinearLayout cell = vertical();
                row.addView(cell, new LinearLayout.LayoutParams(0, -2, 1));
                host.buttonIn(cell, i == 0 ? first : second, i == 0 ? a : b);
            }
        }

        private void chooseCustomer() {
            if (modern) {
                boolean separate = options.optBoolean("customer_lookup");
                lookup("Choose customer", separate ? "Name, phone or email" : "Customer name",
                        separate ? "customers" : "customer-vehicles", "", 0,
                        this::uniqueCustomers, this::customerLabel, this::selectCustomer);
            } else {
                List<JSONObject> recent = uniqueCustomers(rows(options, "vehicles"));
                require(!recent.isEmpty(), "Add a customer and vehicle from the Documents list first.");
                new AlertDialog.Builder(host).setTitle("Choose customer")
                        .setItems(recent.stream().map(this::customerLabel).toArray(String[]::new),
                                (dialog, which) -> host.action(() -> selectCustomer(recent.get(which))))
                        .setNegativeButton("Cancel", null).show();
            }
        }

        private List<JSONObject> uniqueCustomers(List<JSONObject> records) {
            java.util.HashSet<Long> seen = new java.util.HashSet<>();
            List<JSONObject> customers = new ArrayList<>();
            for (JSONObject record : records) if (seen.add(record.optLong("customer"))) customers.add(record);
            return customers;
        }

        private String customerLabel(JSONObject row) {
            String label = row.optString("label");
            int separator = label.indexOf(" / ");
            String name = row.optString("customer_name", separator < 0 ? label : label.substring(0, separator));
            String phone = row.optString("phone");
            return phone.isEmpty() ? name : name + "\n" + phone;
        }

        private String vehicleLabel(JSONObject row) {
            String label = row.optString("label");
            String name = row.optString("vehicle_name");
            String plate = row.optString("plate");
            if (!name.isEmpty()) return name + " (" + (plate.isEmpty() ? row.optInt("index") + 1 : plate) + ")";
            int separator = label.indexOf(" / ");
            return separator < 0 ? label : label.substring(separator + 3);
        }

        private void chooseVehicle() {
            require(customerId > 0, "Choose a customer first.");
            if (modern) {
                lookup("Choose vehicle", "Vehicle, plate or VIN", "customer-vehicles", "", customerId,
                        this::vehicleLabel, this::selectVehicle);
            } else {
                List<JSONObject> vehicles = new ArrayList<>();
                for (JSONObject row : rows(options, "vehicles")) if (row.optLong("customer") == customerId) vehicles.add(row);
                require(!vehicles.isEmpty(), "No saved vehicles for this customer.");
                new AlertDialog.Builder(host).setTitle("Choose vehicle")
                        .setItems(vehicles.stream().map(this::vehicleLabel).toArray(String[]::new),
                                (dialog, which) -> host.action(() -> selectVehicle(vehicles.get(which))))
                        .setNegativeButton("Cancel", null).show();
            }
        }

        private void selectVehicle(JSONObject vehicle) {
            require(vehicle.optLong("customer") == customerId, "Choose a vehicle for the selected customer.");
            customerVehicle = vehicle;
            vehicleView.setText(vehicleLabel(vehicle));
            customerMarker.setText(customerId + ":" + vehicle.optInt("index"));
            if (mileage != null) {
                String savedReading = token(vehicle, "mileage");
                mileage.setHint(savedReading.isEmpty() ? "" : "Last saved: " + savedReading);
            }
        }

        private void selectCustomer(JSONObject record) {
            long next = record.optLong("customer");
            if (next == customerId) return;
            boolean differentCustomer = customerId > 0;
            Runnable select = () -> {
                customerId = next;
                customerVehicle = null;
                customerView.setText(customerLabel(record));
                vehicleView.setText("No vehicle selected");
                customerMarker.setText(customerId + ":");
                if (mileage != null) {
                    mileage.setText("");
                    mileage.setHint("");
                }
                if (differentCustomer) for (EntryLine line : lines) line.setVehicle(null);
            };
            if (differentCustomer && lines.stream().anyMatch(line -> line.vehicle != null)) {
                host.confirm("Changing the customer will clear the vehicle overrides on individual lines.", select);
            } else select.run();
        }

        private void chooseItem() {
            lookup("Choose saved item", "Description or category", "items", "", 0,
                    Documents::itemLabel, item -> insertSaved(Collections.singletonList(item), 0, ""));
        }

        private void choosePackage() {
            lookup("Choose service package", "Package name", "packages", "", 0,
                    pack -> pack.optString("name") + "  (" + rows(pack, "lines").size() + " lines)",
                    pack -> insertSaved(rows(pack, "lines"), pack.optLong("id"), pack.optString("name")));
        }

        private void insertSaved(List<JSONObject> items, long packageId, String packageName) {
            require(!items.isEmpty(), "This saved entry has no lines.");
            EntryLine starter = lines.size() == 1 && lines.get(0).isStarter() ? lines.get(0) : null;
            require(lines.size() + items.size() - (starter == null ? 0 : 1) <= lineLimit,
                    "This selection would exceed the " + lineLimit + "-line limit. Remove some lines first.");
            if (starter != null) removeLine(starter);
            for (JSONObject item : items) {
                EntryLine line = new EntryLine(item, packageId, packageName, packageId == 0, false);
                lines.add(line);
            }
            updateLines();
        }

        private void addManual(boolean labour) {
            require(lines.size() < lineLimit, "A document can have at most " + lineLimit + " lines.");
            lines.add(new EntryLine(null, 0, "", true, labour));
            updateLines();
        }

        private void removeLine(EntryLine line) {
            lines.remove(line);
            linesBox.removeView(line.card);
            updateLines();
        }

        private void updateLines() {
            lineCount.setText(lines.size() + " of " + lineLimit + " lines");
            for (int i = 0; i < lines.size(); i++) lines.get(i).updateLabel(i + 1);
            updateSummary();
        }

        private void refreshEntryState() {
            host.confirm("Reload the host's next document state without losing your entries. If a previous save might "
                    + "have succeeded, check the document list before posting again.", () -> {
                ScreenRequest request = new ScreenRequest(false);
                host.refresh(() -> {
                    if (!request.current()) return;
                    JSONObject latest = invoiceOptions();
                    require(latest != null && overview().optBoolean("entry_options"), "Invoice entry is no longer available on this host.");
                    expectedNext = latest.optLong("next");
                    host.message("Host state refreshed. Reselect the customer or line vehicles if their records changed.");
                });
            });
        }

        private void refreshMetadata(String day, Runnable after) {
            ScreenRequest request = new ScreenRequest(false);
            host.postOr(ENTRY_OPTIONS, obj("kind", "metadata", "date", day), reply -> {
                if (!request.current()) return;
                metadata = reply;
                metadataDate = day;
                updateSummary();
                if (after != null) after.run();
            }, () -> {
                if (!request.current()) return;
                host.message("Could not load invoice settings. Try updating tax or reconnect to the host.");
                if (after != null) after.run();
            });
        }

        private void chooseMessage() {
            List<JSONObject> messages = rows(metadata, "messages");
            require(!messages.isEmpty(), metadataDate.isEmpty() ? "Update the invoice settings in Totals first."
                    : "No saved messages are available.");
            new AlertDialog.Builder(host).setTitle("Insert saved message")
                    .setItems(messages.stream().map(value -> value.optString("label")).toArray(String[]::new), (dialog, which) -> {
                        String existing = note.getText().toString();
                        String message = messages.get(which).optString("text");
                        note.setText(existing.trim().isEmpty() ? message : existing + "\n\n" + message);
                    }).setNegativeButton("Cancel", null).show();
        }

        private long rate() {
            return input(documentDate).equals(metadataDate) ? metadata.optLong("tax_rate", -1) : -1;
        }

        private void updateSummary() {
            if (summaryView == null) return;
            if (validityHint != null) {
                int days = metadata.optInt("estimate_valid_days", -1);
                try {
                    validityHint.setText(days >= 0 ? "Shop default: " + LocalDate.parse(input(documentDate)).plusDays(days)
                            : "Blank uses the shop default.");
                } catch (java.time.DateTimeException error) {
                    validityHint.setText("Blank uses the shop default.");
                }
            }
            try {
                Totals totals = totals(false);
                String summary = "Lines before tax  " + money(totals.gross);
                if (totals.discount > 0) summary += "\nDiscount  -" + money(totals.discount);
                if (rate() < 0) summary += modern ? "\nUpdate tax for this date to see the total." : "\nTax and total are calculated by the host.";
                else if (totals.discount <= totals.gross) summary += "\nHST  " + money(totals.tax(rate()))
                        + (totals.blankCount == 0 ? "\nTotal  " : "\nPriced lines total  ") + money(totals.total(rate()));
                if (totals.blankCount > 0) summary += "\nUnpriced lines not included.";
                else if (totals.discount > totals.gross) summary += "\nDiscount exceeds the line amounts.";
                if (totals.target > 0 && rate() >= 0) {
                    if (totals.blankCount == 1 && totals.blank != null) {
                        long solved = totals.solve(rate());
                        summary += solved < 0 ? "\nExact target not reachable." : "\nPrice to reach target: " + money(solved);
                    } else if (totals.blankCount == 0) {
                        summary += totals.total(rate()) == totals.target ? "\nTarget matched." : "\nTotal does not match target.";
                    }
                }
                summaryView.setText(summary);
            } catch (IllegalArgumentException error) {
                summaryView.setText(error.getMessage());
            }
        }

        private Totals totals(boolean strict) {
            Totals totals = new Totals();
            if (modern) {
                totals.discount = optionalMoney(discount);
                totals.target = optionalMoney(target);
                require(totals.discount >= 0, "Discount cannot be negative.");
                require(input(target).isEmpty() || totals.target > 0, "Target total must be positive.");
            }
            for (int i = 0; i < lines.size(); i++) {
                EntryLine line = lines.get(i);
                try {
                    int qty = quantity(line.qty);
                    if (input(line.price).isEmpty()) {
                        totals.blankCount++;
                        if (qty == 1 && line.taxable.isChecked()) totals.blank = line;
                    } else {
                        long amount = qty * unitPrice(line.price);
                        totals.gross += amount;
                        if (line.taxable.isChecked()) totals.taxable += amount;
                    }
                } catch (IllegalArgumentException error) {
                    if (strict) throw new IllegalArgumentException("Line " + (i + 1) + ": " + error.getMessage());
                    throw new IllegalArgumentException("Check quantity or price on line " + (i + 1) + ".");
                }
            }
            require(!modern || totals.gross <= GROSS_LIMIT, "Line amounts exceed the host's document limit of " + money(GROSS_LIMIT) + ".");
            return totals;
        }

        private void fillBlank() {
            long rate = rate();
            require(rate >= 0, "Update tax for the document date before filling the price.");
            Totals totals = totals(true);
            require(totals.target > 0 && totals.blankCount == 1 && totals.blank != null,
                    "Enter a target and leave exactly one taxable line with quantity 1 unpriced.");
            long price = totals.solve(rate);
            require(price >= 0, "That exact target cannot be reached with cent prices and the shop's normal tax rounding.");
            totals.blank.price.setText(decimal(price));
        }

        private void submit(boolean saveDraft) {
            require(customerVehicle != null, customerId == 0 ? "Choose a customer first." : "Choose a vehicle for this customer.");
            require(!lines.isEmpty(), "Add at least one line.");
            String day = checkedDate(documentDate, "Document date", false);
            String dueDay = due == null ? "" : checkedDate(due, "Due date", true);
            require(dueDay.isEmpty() || dueDay.compareTo(day) >= 0, "Due date cannot precede the document date.");
            Totals amounts = totals(true);
            boolean solve = amounts.target > 0 && amounts.blankCount == 1 && amounts.blank != null;
            require(amounts.blankCount == 0 || solve, "Enter each price, or leave one taxable quantity-1 line blank with a target total.");
            if (solve && rate() >= 0) {
                require(amounts.solve(rate()) >= 0, "That exact total cannot be reached with the entered lines and tax rate.");
            }
            if (!solve) {
                require(amounts.gross > amounts.discount, "Total before tax must be positive after discount.");
                if (amounts.target > 0 && rate() >= 0) {
                    require(amounts.total(rate()) == amounts.target, "The entered prices do not match the target total.");
                }
            }
            JSONArray items = new JSONArray();
            for (int i = 0; i < lines.size(); i++) {
                EntryLine line = lines.get(i);
                try { items.put(line.payload(solve && line == amounts.blank)); }
                catch (IllegalArgumentException error) {
                    throw new IllegalArgumentException("Line " + (i + 1) + ": " + error.getMessage());
                }
            }
            JSONObject request = obj("draft", saveDraft, "estimate", estimate,
                    "expected_next", expectedNext, "customer", customerVehicle.optLong("customer"),
                    "vehicle", customerVehicle.optInt("index"), "fingerprint", customerVehicle.optString("fingerprint"),
                    "date", day, "due", dueDay, "lines", items);
            if (modern) {
                if (amounts.discount > 0) put(request, "discount", amounts.discount);
                if (amounts.target > 0) put(request, "total_target", amounts.target);
                String reading = checked(mileage, "Odometer", 64, false);
                if (!reading.isEmpty()) put(request, "mileage", reading);
                String message = note.getText().toString().trim();
                require(message.getBytes(StandardCharsets.UTF_8).length <= 4000, "Note exceeds 4,000 UTF-8 bytes.");
                require(message.chars().noneMatch(ch -> Character.isISOControl(ch) && ch != '\n' && ch != '\r' && ch != '\t'),
                        "Note contains an unsupported control character.");
                if (!message.isEmpty()) put(request, "note", message);
                if (validUntil != null) {
                    String through = checkedDate(validUntil, "Valid through", true);
                    require(through.isEmpty() || through.compareTo(day) >= 0, "Valid through cannot precede the document date.");
                    if (!through.isEmpty()) put(request, "valid_until", through);
                }
            }
            Runnable save = () -> write(COMPANY + "/invoices", request,
                    estimate ? "Estimate saved." : saveDraft ? "Draft saved." : "Invoice posted.", Documents.this::backToList);
            if (saveDraft || estimate) save.run();
            else {
                String preview = amounts.target > 0 ? money(amounts.target) + " target total"
                        : rate() >= 0 ? money(amounts.total(rate())) + " including HST" : "Tax calculated by the host";
                host.confirm("Post invoice for " + customerVehicle.optString("label") + " dated " + day
                        + "?\n\n" + preview, save);
            }
        }

        private final class Totals {
            long gross, taxable, discount, target;
            int blankCount;
            EntryLine blank;

            long tax(long rate) { return tax(rate, 0); }

            long tax(long rate, long addedTaxable) {
                long taxableNet = taxable + addedTaxable;
                long all = gross + addedTaxable;
                // The quotient is at most the entered discount because taxable net is at most all net.
                long prorated = all == 0 ? 0 : BigInteger.valueOf(discount).multiply(BigInteger.valueOf(taxableNet))
                        .divide(BigInteger.valueOf(all)).longValue();
                long product = (taxableNet - prorated) * rate;
                return (product >= 0 ? product + 5000 : product - 5000) / 10000;
            }

            long total(long rate) { return gross - discount + tax(rate); }

            long solve(long rate) {
                // The host rounds tax after prorating discount across taxable and non-taxable lines.
                long lo = Math.max(0, discount - gross), hi = Math.min(PRICE_LIMIT, GROSS_LIMIT - gross);
                while (lo <= hi) {
                    long candidate = (lo + hi) / 2;
                    long actual = gross + candidate - discount + tax(rate, candidate);
                    if (actual == target) return candidate;
                    if (actual < target) lo = candidate + 1;
                    else hi = candidate - 1;
                }
                return -1;
            }
        }

        private final class EntryLine {
            final LinearLayout card;
            final TextView heading, caption;
            final EditText desc, qty, price, hours, employeeMarker, vehicleMarker;
            final Spinner category;
            final CheckBox taxable;
            final long packageId;
            final String packageName;
            String employee = "";
            JSONObject vehicle;
            TextView employeeView, vehicleView;

            EntryLine(JSONObject item, long packageId, String packageName, boolean expanded, boolean labour) {
                this.packageId = packageId;
                this.packageName = packageName;
                card = host.cardContainer();
                LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(-1, -2);
                params.setMargins(0, host.dp(6), 0, host.dp(6));
                linesBox.addView(card, params);
                LinearLayout header = new LinearLayout(host);
                header.setGravity(Gravity.CENTER_VERTICAL);
                card.addView(header);
                heading = new TextView(host);
                heading.setTextSize(16);
                heading.setTypeface(null, Typeface.BOLD);
                heading.setMaxLines(2);
                header.addView(heading, new LinearLayout.LayoutParams(0, -2, 1));
                host.smallButtonIn(header, "Remove", () -> removeLine(this));
                caption = new TextView(host);
                card.addView(caption);
                LinearLayout editor = host.collapsibleIn(card, "Edit line", expanded);
                desc = host.fieldIn(editor, "Description", item == null ? "" : item.optString("description"));
                category = host.choicesIn(editor, "Category", CATEGORIES);
                category.setSelection(item == null ? (labour ? 0 : 1)
                        : Math.max(0, CATEGORIES.indexOf(item.optString("category"))));
                LinearLayout amounts = new LinearLayout(host);
                editor.addView(amounts);
                LinearLayout qtyCol = vertical(), priceCol = vertical();
                amounts.addView(qtyCol, new LinearLayout.LayoutParams(0, -2, 1));
                amounts.addView(priceCol, new LinearLayout.LayoutParams(0, -2, 1));
                qty = host.fieldIn(qtyCol, "Quantity", item == null ? "1" : item.optString("quantity", "1"));
                qty.setInputType(InputType.TYPE_CLASS_NUMBER);
                price = host.moneyFieldIn(priceCol, "Unit price", item == null ? "" : decimal(item.optLong("price")));
                taxable = new CheckBox(host);
                taxable.setText("Taxable (HST)");
                taxable.setChecked(item == null || item.optBoolean("taxable"));
                editor.addView(taxable);
                if (modern) {
                    LinearLayout extras = host.collapsibleIn(editor, "Labour & line vehicle", false);
                    hours = host.moneyFieldIn(extras, "Labour hours per unit", item != null && item.optLong("hours") != 0
                            ? decimal(item.optLong("hours")) : "");
                    employeeView = new TextView(host);
                    extras.addView(employeeView);
                    employeeView.setText("Employee: unassigned");
                    employeeMarker = formMarker(extras);
                    host.smallButtonIn(extras, "Assign employee", this::chooseEmployee);
                    vehicleView = new TextView(host);
                    extras.addView(vehicleView);
                    vehicleView.setText("Vehicle: document default");
                    vehicleMarker = formMarker(extras);
                    host.smallButtonIn(extras, "Choose line vehicle", this::chooseVehicle);
                    host.smallButtonIn(extras, "Use document vehicle", () -> setVehicle(null));
                    watch(DocumentForm.this::updateLines, hours);
                } else hours = employeeMarker = vehicleMarker = null;
                watch(DocumentForm.this::updateLines, desc, qty, price);
                watch(category, DocumentForm.this::updateLines);
                taxable.setOnCheckedChangeListener((button, checked) -> updateLines());
            }

            boolean isStarter() {
                return packageId == 0 && input(desc).isEmpty() && input(price).isEmpty() && input(qty).equals("1")
                        && category.getSelectedItemPosition() == 1 && taxable.isChecked() && vehicle == null
                        && employee.isEmpty() && (hours == null || input(hours).isEmpty());
            }

            void updateLabel(int number) {
                heading.setText(number + ". " + (input(desc).isEmpty() ? "New line" : input(desc)));
                String details = selected(category);
                try { details += "  |  " + (input(price).isEmpty() ? "Unpriced" : money(quantity(qty) * unitPrice(price))); }
                catch (IllegalArgumentException error) { details += "  |  Check price or quantity"; }
                details += taxable.isChecked() ? " + HST" : "  |  No HST";
                if (!packageName.isEmpty()) details += "\nPackage: " + packageName;
                if (!employee.isEmpty()) details += "\nEmployee: " + employee;
                if (vehicle != null) details += "\nVehicle: " + vehicle.optString("vehicle_name", vehicle.optString("label"));
                caption.setText(details);
            }

            void chooseEmployee() {
                require(!metadataDate.isEmpty(), "Update the invoice settings in Totals first.");
                pickEmployee(metadata, employee, choice -> {
                    employee = choice;
                    employeeMarker.setText(employee);
                    employeeView.setText(employeeCaption(employee));
                    updateLines();
                });
            }

            void chooseVehicle() {
                require(customerVehicle != null, "Choose a customer and vehicle first.");
                long customer = customerVehicle.optLong("customer");
                lookup("Choose line vehicle", "Vehicle or plate", "customer-vehicles", "", customer,
                        row -> row.optString("label"), choice -> {
                            require(choice.optLong("customer") == customer, "Choose a vehicle belonging to this customer.");
                            setVehicle(choice);
                        });
            }

            void setVehicle(JSONObject choice) {
                if (!modern) return;
                vehicle = choice;
                vehicleMarker.setText(choice == null ? "" : choice.optString("index") + ":" + choice.optString("fingerprint"));
                vehicleView.setText("Vehicle: " + (choice == null ? "document default" : choice.optString("label")));
                updateLines();
            }

            JSONObject payload(boolean blankPrice) {
                String chosenCategory = selected(category);
                JSONObject payload = obj("description", checked(desc, "Description", 240, true), "category", chosenCategory,
                        "quantity", quantity(qty), "unit_price", blankPrice ? JSONObject.NULL : unitPrice(price),
                        "taxable", taxable.isChecked());
                if (modern) {
                    long billedHours = checkedHours(hours);
                    if (billedHours > 0) put(payload, "hours", billedHours);
                    if (!employee.isEmpty()) put(payload, "employee", employee);
                    if (vehicle != null) {
                        put(payload, "vehicle", vehicle.optInt("index"));
                        put(payload, "vehicle_fingerprint", vehicle.optString("fingerprint"));
                    }
                    if (packageId > 0) put(payload, "package", packageId);
                }
                return payload;
            }
        }
    }

    private final class LineFields {
        final EditText description;
        final Spinner category;
        final EditText quantity;
        final EditText price;
        final CheckBox taxable;

        LineFields(JSONObject line, boolean chooseCategory) {
            description = host.field("Line description", line == null ? "" : line.optString("description"));
            category = chooseCategory ? host.choices("Category", CATEGORIES) : null;
            quantity = host.field("Quantity", line == null ? "1" : Long.toString(line.optLong("quantity")));
            quantity.setInputType(InputType.TYPE_CLASS_NUMBER);
            price = host.moneyField("Unit price", line == null ? "" : decimal(line.optLong("price")));
            taxable = new CheckBox(host);
            taxable.setText("Taxable (HST)");
            taxable.setChecked(line == null || line.optBoolean("taxable"));
            host.body.addView(taxable);
        }

        String description() {
            return checked(description, "Line description", 240, true);
        }

    }
}
