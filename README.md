# ShopLedger desktop accounting

A Rust/eframe desktop accounting application for an Ontario auto shop. The first launch retains the existing labelled sample business. Use the company-name button or **Daily operations → Companies** to create a real company with fresh books; each company has its own SQLite file, settings, records, receipts, exports, and backups. Archives remain searchable and printable, and changes in an archived company are blocked.

## Tabs, history and searches

Use **+ Tab** for another workspace or **Duplicate** to copy the current tab and its draft/filters. Each tab keeps its page searches, dates, selected records and entry fields while you move between tabs. **Back / Forward** restores previous pages and record views; invoice and expense drafts remain available when you return. Closing a tab containing an entry form asks before discarding it. Company switching keeps each company's tabs separate and restores them when you return during the current app session; tabs and unsaved forms are not retained after closing the application. Posted records always use the shared current company data, not a separate copy of its books.

The top **Search all records** searches the active company's saved records across every date, including invoices/estimates, customers and vehicles, payments, purchases, vendors, journals, deposits/credits/refunds, recurring bills, assets, interest, bank imports/reconciliations, tax records, saved reports, catalog/price changes, attachments' filenames, versions/snapshots, audit events and settings. Results open their exact record and offer **Open in new tab**. Search supports names, phones, plates/VINs, notes, amounts, multiple words and `*`/`?` wildcards, with a record-type filter and category navigation. Results are grouped under Invoices, Estimates, Customers & vehicles, Purchases & suppliers, Payments & customer funds, Items & pricing, Banking & journals, Assets & renewals, Tax & reports, History & audit, and Company settings. Each category has a matching-record count; select one category, collapse/expand sections, or show more records within that section. Counts cover the full search, so busy categories cannot crowd other categories out of a global result limit. History and settings start collapsed to keep the everyday records easy to reach. Category preferences stay with each tab. It searches saved text and metadata rather than reading text inside receipt images.

Every workspace has its own **Search this page** field. These queries stay separate from the global search and from other tabs/pages. Invoice, customer, purchase and journal lists filter in place; overview, catalog, banking, reports, settings and daily operations show matching records in their workspace until cleared. Global results ignore list date/status filters so an old record can still be opened directly.

Click a transaction heading in **Journals & ledger** to open its invoice, purchase or other source record; manual entries and transfers open their full journal details. **View journal entry** always shows the exact entry and its debit/credit splits. Bank ledger rows also open the exact journal entry. The journal includes cash payments as well as sales, purchases and cash receipts.

Keyboard shortcuts: Ctrl+T opens a tab, Ctrl+W closes it with draft protection, Ctrl+Tab switches tabs, Ctrl+L focuses global search, and Alt+Left/Right moves back/forward (Command replaces Ctrl for the standard Command shortcuts on macOS).

## Expanded popup workspaces

Invoice/estimate editors, document details, customers, expenses, branding, printing, payments, and the other operational popup cards have a **Full screen** button. It expands the card to fill the application window; **Restore window** returns to its smaller size without clearing draft fields. F11 toggles the same view while a popup is open. The expanded state follows the tab, and larger tables/forms use the extra width with scrolling for long content.

## Faster invoice and estimate workflow

Start from **New invoice**, **New estimate**, or the shortcuts on a customer card. Type a customer's name, phone, or email and click a match or press Enter; the customer's only vehicle is selected automatically. For multiple vehicles, search make/model, year, plate, or VIN. Existing selected search text is selected when you return to the field, so typing replaces it. **Add vehicle → Save & use this vehicle** adds to the selected customer without discarding invoice lines, notes, or dates. Services and parts can be searched in the line picker; internal employee/hour controls stay in an optional section. A blank or whitespace-only discount is treated as zero for totals, drafts, estimates, invoices and exact-total assistance; invalid nonempty discounts still report an error.

**Invoices & estimates → Estimates** provides customer filtering and Open, Accepted, Expiring soon, Expired, Declined, Converted, and All estimates views. Customer cards also open that customer's estimates directly. New estimates default to 30 days' validity, adjustable per document and in settings. Open estimates expire after their valid-through date; accepted estimates remain awaiting invoice. Renewing an expired quote reopens it and records the action.

**Convert to invoice** previews invoice/due dates, odometer, and totals. It creates one new linked invoice, preserves the original estimate, and provides links in both directions. Repeating conversion opens the existing invoice instead of posting twice. A timeline retains saved quote versions and acceptance, renewal, expiry, conversion, and linked-invoice void events. The printed estimate remains a quote with its validity date, and the invoice references its source estimate. Quotes and drafts do not update a vehicle's last service odometer until an invoice posts.

Older versions converted estimates in place and discarded their original state. The update preserves those existing invoices and does not fabricate missing estimate versions or links. Existing unconverted estimates receive the editable default validity with an explicit migration event; review their dates if the shop used a different policy.

## Company invoice and estimate design

Open **Settings & data → Customize printed pages** to choose a company-specific PNG/JPEG logo, accent color, Modern/Classic/Compact layout, logo position, headings, tagline and page footer. Logos are resized and embedded in the company file, so backups and exports preserve them even if the original image moves. Each company has an independent design.

The designer now has a live page preview next to its controls, drawn from the same page plan as the exported PDF. Changes to the layout, logo, colors, headings, field visibility, section order, text size (9–11 pt) and spacing (90–140%) update the sample immediately. Switch between invoice/estimate previews, zoom in, and navigate pages when wording runs onto additional pages. Modern uses a bold title/table band, shaded letterhead and a separate totals panel; Classic uses a centered document title, ruled letterhead and spacious rows; Compact uses a smaller header/font and tighter rows to fit more items. The preview creates no bookkeeping transactions and needs no external PDF viewer.

**Save design** applies the chosen appearance to newly generated documents. A PDF already opened or saved keeps its existing appearance; use Print / preview again to regenerate it.

Choose whether the customer or vehicle appears first, place job notes before items or after totals, and show or hide company phone/email, plate/VIN and odometer. Unit prices are optional. Add separate payment instructions for invoices and acceptance information for estimates. **Preview invoice PDF** and **Preview estimate PDF** open sample PDFs using unsaved changes without creating transactions; **Save design** applies the appearance to newly generated printed, saved and emailed PDFs, including regenerated older documents. Closing or discarding without saving keeps the saved design.

Zero-value discounts are omitted from both estimates and invoices; real discounts still print. Required document status, dates, customer/vehicle, tax, totals, and the original legal wording remain. Posted company/customer/vehicle/legal details stay snapshotted while the current company's design controls appearance. Multipage documents repeat the branded header and include page numbers; item tables repeat their headings across page breaks and totals stay together.

## Daily operations

- Customers, optional VINs/plates, multiple vehicles, odometer readings, inline customer/vehicle creation, and service history.
- Drafts, estimates, acceptance/decline/expiry statuses, editable quotes, conversion to posted invoices, catalog items, saved service packages, parts markup, hidden billed hours, employee attribution, discounts, and exact-total price assistance using ordinary whole-cent tax rounding.
- Manage employee names in **Settings & data → Billing & operations**. The invoice and estimate labor-line employee picker uses this roster; removing an employee keeps their name on previously saved documents. Employee attribution is for billed-hours reporting, not payroll or time-clock tracking.
- **Print / preview** and email controls on invoice details. Create a PDF, open its exact preview, save a chosen copy, select a configured printer and copies, and submit a print job. Paid invoices serve as receipts. Posted print details snapshot customer, vehicle, shop, and footer information. Internal hours never print.
- Multiple and partial customer payments, refundable deposits, taxable prepayments, application of funds, linked credit notes, customer refunds, optional cash rounding with a separate account, customer statements by date/vehicle, and reminder letters.
- Supplier records, multi-line expenses with per-line tax eligibility, paid expenses and unpaid bills, partial bill payments, supplier credits and returns, application to another bill, supplier refunds, and automatically resized JPEG/PNG receipt attachments.
- Recurring bill templates, automatic or manual generation, renewal dates and advance alerts, fixed-asset acquisition, and idempotent straight-line book depreciation.
- Adjustable interest policies, invoice overrides, an annual rate compounded monthly, configurable grace/cutoff, proposed or automatically posted linked charges, logged edits/cancellations/waivers, and payments. Imported history is always exempt. Interest is disabled until explicitly enabled and approved in the policy screen. The first monthly charge is one month after due date plus grace.

## Books and reports

Separate sales, purchases, cash receipts, cash payments, and general journals feed one balanced general ledger. Posted corrections use reversals or credits. Company files use transactions and an optimistic revision check so a stale window cannot overwrite another window's saved changes. Closed-period posting requires an audited override.

The chart of accounts supports new accounts and bank/card/loan balances, opening entries, accountant split journals, bank transfers, bank CSV review and matching, and statement reconciliation that cannot complete with a difference. Reconciled ledger entries cannot be selected twice.

Reports include monthly revenue/cost/profit/margin KPIs, outstanding customers, profit and loss across all expense accounts, full balance sheet, trial balance, cash flow, sales analyses, expenses, payment methods, aging, hidden billed hours, statements, price history, saved report views, and a year-end accountant package. Data exports contain CSV tables for the original records and all operational records, plus a complete JSON export.

Ontario regular-method HST working papers include source sales and purchase totals, explicit adjustments, eligible ITCs, instalment/rebate inputs, remittance/refund entries, and saved reviewed-return snapshots. Tax remittances do not reduce reported sales tax. Effective-dated rates are frozen on invoices. Refundable deposits and taxable advance payments have distinct treatment; applying or refunding a taxable prepayment reverses its previously recognized HST without counting it twice.

The HST screens are reviewable working papers, not a CRA filing service or a certification of legal/tax compliance. Your accountant should confirm the chart, opening balances, tax eligibility, adjustments, period reporting, and book-versus-tax depreciation. A mixed purchase's aggregate return is prorated across its expense accounts and ITC proportions; line-specific exceptions need a reviewed adjustment. Exact customer totals that cannot be reached using normal tax rounding are rejected. Lawyer-reviewed footer wording must be supplied by the business.

## Imports, backups, and connected features

**Daily operations → Imports & recovery** provides a CSV column-mapping preview for customers, items, accounts, historical invoices, opening receivables/payables, payments, and bank transactions. Historical invoices expect one summary row per invoice, do not enter the live ledger, and preserve memos; unclear vehicles are explicitly flagged. Exact import batches and bank matches are protected against duplicate posting. Validate your own QuickBooks exports and reconcile the opening trial balance before switching from the old books.

Local dated backups include receipt files. A validated plain or encrypted database backup can be restored as a separate company, preserving the current company. Encrypted emailed backups contain the database only. Gmail uses an app password, with optional Windows Credential Manager or Linux OS-keyring storage; passwords are not saved in the business database. Monthly backup checks catch missed periods on startup and while the app stays open. Sending is explicit or requires the enabled schedule and saved credentials. No email is sent by default.

An optional private-network companion displays balances, customer/vehicle history, and invoice PDFs on a phone or another shop computer. It is **read-only**, uses a generated private access link, is off by default, and stops when the company switches or the app closes. Transaction entry is in the desktop application. Do not expose the local companion port to the public internet.

## Environment and verification

Build with `cargo build` and run with `cargo run`. The provided offline environment can use `CARGO_HOME="$PWD/.cargo" cargo build --offline`. Linux runtime integration uses system SQLite3, `lp`/`lpstat` (configured CUPS printing), `xdg-open` (PDF viewer), `zenity` (file chooser), `curl` (Gmail SMTP over TLS), `openssl` (password-protected backups), and optionally `secret-tool` (OS-keyring credentials). On Windows, saved credentials use Windows Credential Manager. Missing integrations report an error instead of claiming success.

Run `cargo test` for bookkeeping scenarios, credit/deposit/prepayment tax flows, bill payments/returns, interest, depreciation, reconciliation, isolation of company files, stale-window protection, backups and restore, encryption, CSV import behavior, email MIME construction, print snapshots, archive protection, and rendering every workspace and operational dialog. Tests never send real emails or submit physical print jobs. A configured physical printer and the business's actual email credentials/exports are still needed for those external acceptance tests.

`cargo run -- --screenshot shots/now.png` opens without requesting focus, draws about 120 frames, saves a PNG, and exits; screenshot windows stay below other windows on Windows. Craft Anything's rebuild check also validates the build and native screenshot output.

Company registry and legacy sample data are under `data/`. New company books are under `data/companies/`; company-relative `receipts/`, `backups/`, and `exports/` folders hold related files. Font licences for DejaVu Sans and DejaVu Sans Mono are included in `assets/`.
