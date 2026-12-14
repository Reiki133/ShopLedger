# ShopLedger

ShopLedger helps Ontario auto shops manage customers, vehicles, invoices, bills, and bookkeeping. The desktop app keeps your books on the shop computer. You can also connect from another desktop or an Android device if you set up remote access.

## Start here

1. **Try the sample business.** It opens the first time you run ShopLedger. Use it to practise without changing your real books.
2. **Create your company.** Click the company name at the top of the app, or open **Daily operations → Companies**. Each company has its own books, settings, and receipts.
3. **Check your starting balances.** If you are moving from another system, review the import preview and check the opening trial balance against your old books before posting new transactions.
4. **Make a backup.** Use **Daily operations → Imports & recovery**. Keep an extra copy away from the shop computer.

Archived companies are still available to search and print, but you cannot change their records.

## Everyday tasks

| What you want to do | Where to go |
| --- | --- |
| Create an invoice or estimate | **+ New** at the top, or start from a customer or vehicle card. |
| Find a customer, vehicle, or old invoice | Use **Search all records** at the top. Try a name, phone number, plate, VIN, or invoice number. |
| Record a customer payment, deposit, or credit | Open the customer card or invoice. Use the payment controls to record or apply the money. |
| Enter a supplier bill or attach a receipt | Open **Suppliers & bills**, or choose **Purchase** from **+ New**. |
| Reuse common parts or jobs | Save items and service packages under **Items & packages**. |
| Review billed hours, record wages, or export a wage report | Open **Work → Employees**. |
| Match bank transactions or reconcile a statement | Open **Banking**. |
| Review reports or HST figures | Open **Reports & HST**. |
| See the bookkeeping behind a transaction | Open **Journals & ledger** to review the debits and credits. If you’re reviewing a transaction in **Chart of Accounts**, click **Open Transaction** beside **Close transaction** to open the linked record or full journal entry. |

### Invoices and estimates

Search for the customer, pick their vehicle, and add parts or services. You can add another vehicle without starting the invoice over. Click a date field to open its calendar, or type the date directly on desktop. To calculate an amount in a supported field, enter an expression like `2 * 45.50`.

Before posting, ShopLedger checks that the customer, vehicle, and invoice lines are complete. It also warns if a recent invoice or supplier bill has the same party and total. The warning can be reviewed and confirmed, but duplicate documents can still be posted when intended.

Estimates have a valid-through date. When the customer accepts, use **Convert to invoice**. ShopLedger keeps the original estimate and links it to the new invoice. A posted invoice can be opened for printing, PDF export, or email. Internal billed hours do not print on customer documents.

To change the logo, layout, or wording of newly generated PDFs, open **Settings & data → Business & data → Customize printed pages**. Preview the design before saving. Existing PDF files do not change until you generate a new copy.

### Tabs, search, and shortcuts

- Use **+ Tab** to open another workspace. Tabs remember what you were working on while the app is open. **Back** and **Forward**, including your mouse’s side buttons, follow the history of the active tab.
- **Search all records** looks through saved company records across all dates. **Search this page** filters the current workspace. Search can find attachment filenames, but it does not read text inside receipt images.
- **Ctrl+I** opens a new invoice without replacing an invoice or bill already being edited. Change shortcuts under **Settings & data → Keyboard shortcuts**.
- Closing a tab with an entry form asks before discarding it. Save drafts you want to keep before quitting ShopLedger. Unsaved forms and tabs do not carry over to the next session.

## Wages and remittances

**Billed hours** track labour charged to customers. They are not hours worked for payroll.

### Record a payroll run

1. Choose **Record wages** from **Work → Employees** or the **+ New** menu. Pick the journal date, then enter each employee’s verified amounts. Put regular wages and bonuses in separate fields. Blank amount fields count as zero; leave an entire row blank to skip that employee.
2. Review gross and net pay before posting. ShopLedger assigns the run reference automatically. If wages are already posted on that date, the app asks whether to cancel or post another run anyway.
3. If the whole run was already paid from one bank account on the journal date, check **Mark run paid when posting**. Otherwise, use **Mark run paid** on the **Wages** tab after making the payment. Either option records one combined bank payment and clears **Wages payable** without recording wages twice.

### Review or correct wages

- Open **Work → Employees → Wages** and choose a date range. The summary shows gross pay, regular wages, bonuses, employee deductions, and net pay. Click an employee’s name to expand their pay periods, or open the **Wages** tab on their employee card.
- Use **Open in Excel** or **Export CSV** to get the totals and all pay-period rows in the selected range, even if the rows are collapsed. Only the latest posted amounts appear in the report; the journal keeps the earlier entries for reference.
- Choose **Edit wages** in wage history or on the journal entry and enter a reason. ShopLedger keeps the original and posts a reversal and a corrected entry. Check older entries against your payroll records if the app can’t recover the full deduction breakdown. If the run is already paid, this edit can’t change net pay; reverse an erroneous payment first or record a separate adjustment for money that actually moved.
- On the profit and loss report, **Wages and salaries** is grouped under **Cost of Goods Sold (COGS)** by default.

### Record a remittance

After paying the CRA, open **Employees → Wages → Record payroll remittance**. Enter the payment date, bank account, and confirmation or bank reference. Enter the amounts actually paid for income tax, CPP/CPP2, and EI. Use **Fill outstanding amounts** only if those balances match your payment. Record payments to other organizations separately under **Other deductions**.

ShopLedger records payroll and remittances in the books. It does not calculate payroll deductions, send money, or file returns.

## Banking, HST, and reports

- Import bank transactions under **Daily operations → Imports & recovery**. In **Banking**, match lines to transactions already in the books rather than recording them again. Reconcile the account against your bank statement.
- Use the profit and loss, balance sheet, trial balance, cash flow, and aging reports to review your books. Export reports and transaction details for your accountant.
- ShopLedger prepares Ontario regular-method HST working papers for review. It does not file your HST return or certify compliance. Ask your accountant to review tax eligibility, opening balances, adjustments, and the difference between book depreciation and tax depreciation.
- Posting to a closed accounting period is restricted. Where an override is available, it must be confirmed and is logged.

### Correct a posted transaction

Use **Reverse transaction** on supported journal entries, such as manual entries, transfers, customer and supplier payments, and payroll payments and remittances. Enter the reversal date and a reason. ShopLedger posts the opposite entry and keeps the original. It does not move money. If the entry was matched to a bank transaction or reconciled, undo the reconciliation or match first, as applicable.

Not every entry can be reversed from the journal. If the option is unavailable, open the original invoice, bill, or other source record and use its available credit, void, or correction action. Avoid posting the same transaction again to fix a mistake.

## Imports and backups

**Daily operations → Imports & recovery** lets you preview how CSV columns will be imported. Check the preview before importing. Historical invoice imports expect one summary row per invoice and do not add those invoices to the live ledger. Verify opening balances separately.

Local dated backups include receipts. An approved backup can be restored as a separate company without replacing your live books. Encrypted backups sent by email contain the database only, not the receipt files. Email is off by default. Keep an independent backup and check that it restores before you need it.

Validated backups run when an existing company opens and can be configured to run every 1–24 hours while ShopLedger is open. A close backup is enabled by default. Configure these options under **Settings & data → Backups & exports**. Every validated backup checks SQLite integrity and reloadable company data before it is published.

## Remote access

Use **Settings & data → Remote access** on the shop computer:

1. Set the remote password for `owner` and click **Start hosting**. Leave **Allow remote entry and posting** off for read-only access. Remote clients do not have every desktop feature.
2. Create a separate invitation for each device. On Android, scan the QR code to fill in the IP address, port, and secret. For manual pairing, use **Copy secret key** and enter the IP address and port separately on the remote device. On desktop, use **Connect to ShopLedger Server**. Share the secret privately and the password separately.
3. Sign in with the remote password. Invitations expire after 48 hours and can be used once. Revoke old or lost devices from the host’s **Remote access** screen.

**Outside the shop:** Enable **Connect from outside the shop** before starting hosting. ShopLedger detects the connection’s public IPv4 address, but it does not configure the router or firewall. Forward the displayed TCP port to the shop computer and use an outside-address invitation. If your internet provider blocks incoming connections or uses shared addressing (CGNAT), use a private VPN instead. If the public address changes, restart hosting and re-pair off-site devices. QR pairing verifies the host’s certificate on the first connection. Manual pairing remembers the certificate it sees on the first connection, so enter an address you trust.

Hosting from the desktop stops when you close ShopLedger or switch companies. If a remote entry has not appeared on the shop desktop, use **Reload saved company records** when no editors are open. The older **Private network companion** in Daily operations is a separate, read-only tool for the local network. Do not expose its port to the internet.

## Technical setup

### Build and test

```sh
cargo build --locked
cargo run --locked
cargo test --locked
```

For the provided offline environment, use `CARGO_HOME="$PWD/.cargo" cargo build --offline`. On Linux, integrations can use system SQLite, CUPS (`lp` and `lpstat`), `xdg-open`, `zenity`, `curl`, and `openssl`. Desktop remote pairing on Linux requires `secret-tool` and a working keyring. Windows uses Windows Credential Manager for saved credentials.

`cargo run -- --screenshot shots/now.png` opens the app, captures a PNG, and exits. Tests do not send real email or print physical pages. Company data is under `data/`, with new companies under `data/companies/`. Font licences are in `assets/`.

### Manually managed remote hosts

Keep the host state directory private, outside the company and web directories. Use mode `0700` on Unix or a private Windows ACL. Supply the password on standard input, not as a command-line argument or in shell history.

```sh
shopledger remote-host set-password /path/to/private-state owner
shopledger remote-host check-local /path/to/private-state 8765 /path/to/company.sqlite
shopledger remote-invite issue /path/to/private-state https://books.example.com "Home laptop"
```

Replace `check-local` with `serve-local` to start the backend. Configure your HTTPS reverse proxy to forward to `http://127.0.0.1:8765`. Do not expose the backend port itself. For host-side TLS through a TCP tunnel, use `check-https` or `serve-https` and supply `<cert-chain.pem> <private-key.pem>` after the port. The certificate must be trusted and match the client’s hostname. Both modes bind only to loopback.

Start read-only. Add only the options you need after the company path: `--allow-invoices`, `--allow-bills` (also enables receipt uploads), `--allow-payments`, `--allow-corrections`, or `--allow-backups`. Write-enabled hosting requires verified restore points before sign-in and before writes. A configuration check does not test the remote network, certificate trust, or device keyring. Test with a sample company before enabling writes to live books.

| Task | Command |
| --- | --- |
| List device and invitation IDs | `shopledger remote-invite list /path/to/private-state` |
| Cancel an unused invitation | `shopledger remote-invite cancel /path/to/private-state <invitation-id>` |
| Revoke a device | `shopledger remote-invite revoke /path/to/private-state <device-id>` |
| List restore points | `shopledger remote-host list-points /path/to/private-state` |
| Recover to a new directory | `shopledger remote-host recover-point /path/to/private-state <restore-point-filename> <new-directory>` |
| Unpack an encrypted remote backup | `shopledger remote-backup-unpack <archive.slbackup> <new-directory>` |

Use a separate password for an encrypted remote backup and provide it on standard input when unpacking. These archives include books and receipts, not remote credentials or device registrations. Check recovered books and receipts before pointing the host at them. Recovery leaves the original live files intact.
