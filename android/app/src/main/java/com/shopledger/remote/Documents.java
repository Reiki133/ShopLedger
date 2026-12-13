package com.shopledger.remote;

import android.text.InputType;
import android.view.View;
import android.widget.CheckBox;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.Spinner;

import org.json.JSONArray;
import org.json.JSONObject;

import java.math.BigDecimal;
import java.nio.charset.StandardCharsets;
import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.GregorianCalendar;
import java.util.List;
import java.util.Locale;
import java.util.TimeZone;

import static com.shopledger.remote.MainActivity.cents;
import static com.shopledger.remote.MainActivity.date;
import static com.shopledger.remote.MainActivity.money;
import static com.shopledger.remote.MainActivity.obj;
import static com.shopledger.remote.MainActivity.rows;

final class Documents {
    private static final String COMPANY = "/v1/company";
    private static final String DOCUMENTS = COMPANY + "/documents";
    private static final int PDF_LIMIT = 16 * 1024 * 1024;
    private static final int LINE_LIMIT = 6;
    private static final long PRICE_LIMIT = 100_000_000L;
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
        screen("Documents", () -> {
            viewVersion++;
            host.home();
        });
        EditText search = host.field("Customer or document number", query);
        host.button("Search all documents", () -> runSearch(checked(search, "Search", 160, true)));
        if (results != null) {
            host.button("Show recent documents", () -> {
                query = "";
                results = null;
                show();
                refreshList();
            });
        }
        host.button("Refresh documents and customer options", this::refreshList);

        JSONObject options = invoiceOptions();
        if (options != null) {
            host.button("New invoice", () -> createDocument(options, false, false));
            host.button("New invoice draft", () -> createDocument(options, true, false));
            host.button("New estimate", () -> createDocument(options, false, true));
            host.button("Add customer and vehicle", () -> createCustomer(options));
        }

        host.heading(results == null ? "Recent documents" : "Results for " + query);
        List<JSONObject> documents = rows(results == null ? overview() : results, "documents");
        if (documents.isEmpty()) {
            host.text(results == null ? "No recent documents." : "No matching documents.");
        }
        for (JSONObject summary : documents) {
            String number = summary.optString("number", "Document");
            if (summary.optLong("id") > 0) {
                host.button(number, () -> open(summary.optLong("id"), summary));
            } else {
                host.heading(number);
            }
            host.text(summary.optString("customer") + " | " + summary.optString("date")
                    + " | " + summary.optString("status"));
            String totals = "Total: " + money(summary.optLong("total"));
            if (!summary.isNull("due")) totals += " | Balance: " + money(summary.optLong("due"));
            host.text(totals);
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
        ScreenRequest request = new ScreenRequest(true);
        host.get(documentPath(id), detail -> {
            if (request.current()) showDetail(id, detail, summary);
        });
    }

    private void showDetail(long id, JSONObject detail, JSONObject summary) {
        String number = detail.optString("number", "Document");
        String documentDate = detail.optString("date");
        String draft = token(detail, "draft_token");
        String conversion = token(detail, "conversion_token");
        String correction = token(detail, "correction_token");
        List<JSONObject> lines = rows(detail, "lines");
        int remaining = detail.optInt("remaining_lines");
        Runnable back = () -> showDetail(id, detail, summary);
        screen(number, this::backToList);

        host.heading(detail.optString("customer"));
        showValue("Vehicle", detail.optString("vehicle"));
        showValue("Date", documentDate);
        showValue("Status", detail.optString("status"));
        showValue("Due date", detail.optString("due_date"));
        showValue("Valid through", token(detail, "valid_until"));
        host.text("Total: " + money(detail.optLong("total")));
        if (!detail.isNull("balance")) host.text("Balance due: " + money(detail.optLong("balance")));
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
        if (lines.isEmpty()) host.text("No lines.");
        for (int i = 0; i < lines.size(); i++) {
            int index = i;
            JSONObject line = lines.get(i);
            host.text((i + 1) + ". " + line.optString("description"));
            host.text(line.optLong("quantity") + " x " + money(line.optLong("price"))
                    + " = " + money(line.optLong("amount")) + (line.optBoolean("taxable") ? " + HST" : ""));
            if (!draft.isEmpty()) {
                host.button("Edit line " + (i + 1), () -> draftLine(id, detail, index, line, back));
                if (lines.size() > 1) {
                    host.button("Remove line " + (i + 1), () -> host.confirm("Remove \""
                                    + line.optString("description") + "\" from the draft?",
                            () -> write(documentPath(id) + "/draft-line/" + index + "/remove",
                                    obj("fingerprint", draft, "date", documentDate),
                                    "Draft line removed. No journal entry posted.", () -> open(id, null))));
                }
            }
        }
        if (remaining > 0) host.text(remaining + " more lines not shown. Export the PDF to see the full document.");
        if (!draft.isEmpty() && remaining == 0 && lines.size() < LINE_LIMIT) {
            host.button("Add draft line", () -> draftLine(id, detail, lines.size(), null, back));
        }

        host.heading("Totals");
        host.text("Subtotal after discount: " + money(detail.optLong("subtotal")));
        if (detail.optLong("discount") != 0) host.text("Discount included: " + money(detail.optLong("discount")));
        host.text("HST: " + money(detail.optLong("tax")));
        host.text("Total: " + money(detail.optLong("total")));
        if (!correction.isEmpty() && !lines.isEmpty()) {
            host.button("Correct a line price", () -> correctPrice(id, correction, lines, back));
        }
    }

    private void recordPayment(long id, JSONObject detail, JSONObject summary, Runnable back) {
        long expectedDue = summary.optLong("due");
        long expectedCount = summary.optLong("payment_count");
        screen("Record payment", back);
        host.heading(detail.optString("number"));
        host.text("Balance due: " + money(expectedDue));
        EditText amount = decimalField("Payment amount", decimal(expectedDue));
        EditText paymentDate = host.field("Payment date (YYYY-MM-DD)", date());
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
                    () -> write(COMPANY + "/payments", request, "Payment posted.", this::backToList));
        });
        host.protectForm();
    }

    private void createCustomer(JSONObject options) {
        screen("Add customer and vehicle", this::backToList);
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
            write(COMPANY + "/customers", request, "Customer and vehicle saved.", this::backToList);
        });
        host.protectForm();
    }

    private void createDocument(JSONObject options, boolean draft, boolean estimate) {
        String type = estimate ? "estimate" : draft ? "invoice draft" : "invoice";
        screen("New " + type, this::backToList);
        List<JSONObject> vehicles = rows(options, "vehicles");
        if (vehicles.isEmpty()) {
            host.text("Add a customer and vehicle before creating a document.");
            host.button("Add customer and vehicle", () -> createCustomer(options));
            return;
        }
        List<String> labels = new ArrayList<>();
        labels.add("Choose customer and vehicle");
        for (JSONObject vehicle : vehicles) labels.add(vehicle.optString("label"));
        Spinner vehicleChoice = host.choices("Customer and vehicle", labels);
        EditText documentDate = host.field("Document date (YYYY-MM-DD)", date());
        EditText due = estimate ? null : host.field("Due date (blank for customer terms)", "");
        if (estimate) host.text("The company's default estimate validity is used.");
        if (draft) host.text("Saving a draft does not post a journal entry.");
        host.heading("Lines");
        EntryLines lines = new EntryLines();
        lines.add();
        String submit = estimate ? "Save estimate" : draft ? "Save draft" : "Post invoice";
        host.button(submit, () -> {
            int index = vehicleChoice.getSelectedItemPosition() - 1;
            require(index >= 0 && index < vehicles.size(), "Choose a customer and vehicle.");
            JSONObject vehicle = vehicles.get(index);
            String day = checkedDate(documentDate, "Document date", false);
            String dueDay = due == null ? "" : checkedDate(due, "Due date", true);
            require(dueDay.isEmpty() || dueDay.compareTo(day) >= 0, "Due date cannot precede the document date.");
            JSONArray items = lines.payload();
            JSONObject request = obj("draft", draft, "estimate", estimate,
                    "expected_next", options.optLong("next"), "customer", vehicle.optLong("customer"),
                    "vehicle", vehicle.optInt("index"), "fingerprint", vehicle.optString("fingerprint"),
                    "date", day, "due", dueDay, "lines", items);
            Runnable save = () -> write(COMPANY + "/invoices", request,
                    estimate ? "Estimate saved." : draft ? "Draft saved." : "Invoice posted.", this::backToList);
            if (draft || estimate) save.run();
            else host.confirm("Post this invoice dated " + day + " for " + labels.get(index + 1) + "?", save);
        });
        host.protectForm();
    }

    private void draftLine(long id, JSONObject detail, int index, JSONObject line, Runnable back) {
        boolean append = line == null;
        screen(append ? "Add draft line" : "Edit draft line " + (index + 1), back);
        LineFields fields = new LineFields(line, append);
        host.button("Save draft line", () -> {
            String description = fields.description();
            int quantity = fields.quantity();
            long price = unitPrice(fields.price);
            boolean taxable = fields.taxable.isChecked();
            require(append || !description.equals(line.optString("description"))
                    || quantity != line.optLong("quantity") || price != line.optLong("price")
                    || taxable != line.optBoolean("taxable"), "Change a line field before saving.");
            JSONObject request = obj("fingerprint", token(detail, "draft_token"), "date", detail.optString("date"),
                    "index", index, "description", description, "quantity", quantity,
                    "price", price, "taxable", taxable,
                    "append_category", append ? selected(fields.category) : JSONObject.NULL);
            write(documentPath(id) + "/draft-line", request,
                    "Draft line saved. No journal entry posted.", () -> open(id, null));
        });
        host.protectForm();
    }

    private void correctPrice(long id, String fingerprint, List<JSONObject> lines, Runnable back) {
        screen("Correct a line price", back);
        host.text("Posts a credit memo and a replacement. The original stays in history.");
        List<String> labels = new ArrayList<>();
        labels.add("Choose a line");
        for (int i = 0; i < lines.size(); i++) {
            JSONObject line = lines.get(i);
            labels.add((i + 1) + ". " + line.optString("description") + " (" + money(line.optLong("price")) + ")");
        }
        Spinner choice = host.choices("Invoice line", labels);
        EditText price = decimalField("New unit price", "");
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

    private final class EntryLines {
        private final List<LineFields> entries = new ArrayList<>();
        private View addButton;

        void add() {
            require(entries.size() < LINE_LIMIT, "A document can have at most six lines.");
            LinearLayout form = host.body;
            if (addButton == null) {
                host.button("Add line", this::add);
                addButton = form.getChildAt(form.getChildCount() - 1);
            }
            LinearLayout group = new LinearLayout(host);
            group.setOrientation(LinearLayout.VERTICAL);
            int firstField = form.getChildCount();
            LineFields fields = new LineFields(null, true);
            host.button("Remove this line", () -> {
                require(entries.size() > 1, "Keep at least one line on the document.");
                entries.remove(fields);
                form.removeView(group);
                addButton.setEnabled(true);
            });
            // Group the controls appended by the host helpers without replacing the screen body.
            while (form.getChildCount() > firstField) {
                View field = form.getChildAt(firstField);
                form.removeViewAt(firstField);
                group.addView(field);
            }
            form.addView(group, form.indexOfChild(addButton));
            entries.add(fields);
            addButton.setEnabled(entries.size() < LINE_LIMIT);
        }

        JSONArray payload() {
            JSONArray payload = new JSONArray();
            boolean positive = false;
            for (LineFields fields : entries) {
                long price = unitPrice(fields.price);
                positive |= price > 0;
                payload.put(obj("description", fields.description(), "category", selected(fields.category),
                        "quantity", fields.quantity(), "unit_price", price, "taxable", fields.taxable.isChecked()));
            }
            require(positive, "At least one line must have a positive unit price.");
            return payload;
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
            price = decimalField("Unit price", line == null ? "" : decimal(line.optLong("price")));
            taxable = new CheckBox(host);
            taxable.setText("Taxable (HST)");
            taxable.setChecked(line == null || line.optBoolean("taxable"));
            host.body.addView(taxable);
        }

        String description() {
            return checked(description, "Line description", 240, true);
        }

        int quantity() {
            String value = quantity.getText().toString().trim();
            require(value.matches("[0-9]{1,5}"), "Quantity must be a whole number from 1 to 10,000.");
            int parsed = Integer.parseInt(value);
            require(parsed >= 1 && parsed <= 10_000, "Quantity must be between 1 and 10,000.");
            return parsed;
        }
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

    private EditText decimalField(String label, String value) {
        EditText field = host.field(label, value);
        field.setInputType(InputType.TYPE_CLASS_NUMBER | InputType.TYPE_NUMBER_FLAG_DECIMAL);
        return field;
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
}
