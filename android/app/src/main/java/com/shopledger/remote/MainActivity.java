package com.shopledger.remote;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.content.ClipData;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.graphics.Typeface;
import android.net.Uri;
import android.os.Bundle;
import android.text.InputType;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.widget.ArrayAdapter;
import android.widget.Button;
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
import java.util.List;
import java.util.Locale;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.Consumer;

public final class MainActivity extends Activity {
    private static final int INK = 0xff19302a, GREEN = 0xff24684f, PAPER = 0xfff6f7f3;
    private static final int SAVE_FILE = 10, READ_RECEIPT = 11;
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private RemoteApi api;
    private RemoteApi.Session session;
    private Runnable back;
    private List<Object> initialForm;
    private AlertDialog busy;
    private Consumer<Uri> filePicked;
    LinearLayout body;
    JSONObject overview = new JSONObject();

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
        if (back == null) super.onBackPressed();
        else action(this::leaveScreen);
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
        setContentView(root);
        body.requestFocus();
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

    private void login() {
        screen("Connect to your shop", null);
        RemoteApi.Profile profile = api.savedProfile();
        text(profile == null ? "On the computer, open Settings & data > Remote access and create a pairing link. For LAN pairing, use the same Wi-Fi or local network."
                : "Paired with " + profile.server() + "\nOnly paste a link if you need to pair again.");
        EditText invite = field("Pairing link", "");
        invite.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_MULTI_LINE
                | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        invite.setMaxLines(4);
        invite.setSaveEnabled(false);
        invite.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        button("Paste pairing link", () -> {
            android.content.ClipboardManager clipboard = getSystemService(android.content.ClipboardManager.class);
            ClipData clip = clipboard == null ? null : clipboard.getPrimaryClip();
            CharSequence text = clip == null || clip.getItemCount() == 0 ? null : clip.getItemAt(0).getText();
            if (text == null || text.length() == 0) throw new IllegalArgumentException("No pairing link on the clipboard.");
            invite.setText(text.toString().trim());
        });
        EditText username = field("Username", profile == null ? "owner" : profile.username());
        EditText password = secret("Server password");
        button("Sign in", () -> {
            String invitation = value(invite), user = value(username).trim(), pass = value(password);
            if (user.isEmpty() || pass.isEmpty()) throw new IllegalArgumentException("Enter the server username and password.");
            password.setText("");
            run("Connecting securely...", false, () -> api.connect(invitation, user, pass), connected -> {
                invite.setText("");
                session = connected;
                home();
                refresh(this::home);
            });
        });
    }

    void home() {
        screen(overview.optString("name", "Your shop"), null);
        if (!overview.has("name")) {
            text("Load your company from the host before opening records.");
        } else {
            heading("Company workspace");
            button("Invoices and estimates", () -> new Documents(this).show());
            button("Supplier bills", () -> new Bills(this).show());
            button("Profit and loss", this::profitLoss);
            if (overview.optBoolean("mobile_workspaces")) {
                button("Business workspaces", () -> new Workspaces(this).show());
            } else {
                text("Update the ShopLedger host to access the additional business workspaces.");
            }
            if (overview.optBoolean("allow_backups")) button("Download encrypted backup", this::backup);
        }
        button("Refresh company", () -> refresh(this::home));
        button("Sign out", this::signOut);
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

    void profitLoss(Runnable back) { profitLoss(LocalDate.now().withDayOfMonth(1).toString(), date(), null, back); }

    private void profitLoss(String from, String to, JSONObject report, Runnable back) {
        screen("Profit and loss", back);
        EditText start = field("From (YYYY-MM-DD)", from);
        EditText end = field("Through (YYYY-MM-DD)", to);
        button("Run report", () -> {
            String first = value(start).trim(), last = value(end).trim();
            if (LocalDate.parse(first).isAfter(LocalDate.parse(last))) {
                throw new IllegalArgumentException("The start date must be on or before the end date.");
            }
            get("/v1/company/profit-loss/" + first + "/" + last, result -> profitLoss(first, last, result, back));
        });
        if (report == null) return;
        JSONArray previous = report.optJSONArray("previous");
        if (previous != null) text("Comparison: " + previous.optString(0) + " to " + previous.optString(1));
        for (JSONObject row : rows(report, "rows")) {
            heading(row.optString("label"));
            text(row.optString("selected") + (row.isNull("previous") ? "" : "   |   Prior: " + row.optString("previous")));
        }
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

    void get(String path, Consumer<JSONObject> done) { request("GET", path, null, done); }
    void post(String path, JSONObject payload, Consumer<JSONObject> done) { request("POST", path, payload, done); }

    private void request(String method, String path, JSONObject payload, Consumer<JSONObject> done) {
        RemoteApi.Session active = activeSession();
        run("Contacting ShopLedger...", true, () -> api.json(active, method, path, payload), done);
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
                    if (authenticated && error instanceof RemoteApi.HttpError http && http.code == 401) clearSession();
                    String detail;
                    if (error instanceof RemoteApi.HttpError || error instanceof IllegalArgumentException) detail = error.getMessage();
                    else if (error instanceof java.net.SocketTimeoutException) detail = "The request timed out. Refresh before repeating any changes.";
                    else if (error instanceof javax.net.ssl.SSLException) detail = "Could not verify the host certificate. For LAN, use a fresh pairing link from the running host.";
                    else if (error instanceof java.net.UnknownHostException || error instanceof java.net.ConnectException
                            || error instanceof java.net.NoRouteToHostException) detail = "Host unreachable. Check that hosting is running, both devices are on the same local network for LAN, and the firewall allows the host port.";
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
    void text(String text) { body.addView(label(text, 16, INK)); }
    void heading(String text) {
        TextView view = label(text, 18, INK);
        view.setPadding(0, dp(10), 0, dp(3));
        view.setTypeface(null, Typeface.BOLD);
        body.addView(view);
    }

    void button(String text, Runnable callback) {
        Button view = new Button(this);
        view.setText(text);
        view.setAllCaps(false);
        view.setTextColor(Color.WHITE);
        view.setBackgroundTintList(ColorStateList.valueOf(GREEN));
        view.setMinHeight(dp(48));
        view.setOnClickListener(clicked -> action(callback));
        body.addView(view, new LinearLayout.LayoutParams(-1, -2));
    }

    EditText field(String name, String initial) {
        TextView label = label(name, 14, INK);
        label.setPadding(0, dp(8), 0, 0);
        body.addView(label);
        EditText field = new EditText(this);
        field.setId(View.generateViewId());
        label.setLabelFor(field.getId());
        field.setSingleLine(true);
        field.setText(initial);
        body.addView(field, new LinearLayout.LayoutParams(-1, -2));
        return field;
    }

    private EditText secret(String name) {
        EditText field = field(name, "");
        field.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD);
        field.setSaveEnabled(false);
        field.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        return field;
    }

    Spinner choices(String name, List<String> choices) {
        TextView label = label(name, 14, INK);
        label.setPadding(0, dp(8), 0, 0);
        body.addView(label);
        Spinner field = new Spinner(this, Spinner.MODE_DIALOG);
        field.setId(View.generateViewId());
        label.setLabelFor(field.getId());
        field.setPrompt(name);
        field.setMinimumHeight(dp(48));
        ArrayAdapter<String> entries = new ArrayAdapter<>(this, android.R.layout.simple_spinner_item, choices);
        entries.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
        field.setAdapter(entries);
        body.addView(field, new LinearLayout.LayoutParams(-1, -2));
        return field;
    }

    private TextView label(String content, int size, int color) {
        TextView label = new TextView(this);
        label.setText(content);
        label.setTextSize(size);
        label.setTextColor(color);
        return label;
    }

    private int dp(int size) { return Math.round(size * getResources().getDisplayMetrics().density); }
    static String value(EditText field) { return field.getText().toString(); }
    static String date() { return LocalDate.now().toString(); }
    static String money(long amount) { return String.format(Locale.CANADA, "$%,.2f", BigDecimal.valueOf(amount, 2)); }

    static long cents(EditText field) {
        String text = value(field).trim().replace("$", "").replace(",", "");
        try {
            if (!text.matches("[+-]?(?:[0-9]+(?:\\.[0-9]{0,2})?|\\.[0-9]{1,2})")) throw new NumberFormatException();
            long amount = new BigDecimal(text).movePointRight(2).longValueExact();
            if (amount < -100_000_000_000L || amount > 100_000_000_000L) throw new ArithmeticException();
            return amount;
        } catch (ArithmeticException | NumberFormatException error) {
            throw new IllegalArgumentException("Enter a valid amount with up to two decimal places.");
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
