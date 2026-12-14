use crate::{data::*, import::*, ops::*, runtime::*};
use std::path::PathBuf;
fn books() -> Data {
    let mut d = Data::default();
    d.next = 10;
    d.customers.push(Customer {
        id: 1,
        name: "Scenario customer".into(),
        email: "customer@example.com".into(),
        vehicles: vec![Vehicle {
            name: "2020 Test Car".into(),
            ..Default::default()
        }],
        ..Default::default()
    });
    d.normalize();
    d
}
fn sell(d: &mut Data, number: &str, net: i64, date: &str) -> u64 {
    d.issue(Invoice {
        id: 0,
        number: number.into(),
        customer: 1,
        vehicle: 0,
        mileage: "120000".into(),
        date: date.into(),
        due: date.into(),
        lines: vec![Line {
            description: "Parts and service".into(),
            category: "Labour".into(),
            qty: 1,
            price: net,
            taxable: true,
            hours: 50,
            employee: "Technician".into(),
            vehicle: None,
            service_package: None,
        }],
        discount: 0,
        rate: d.tax_rate(date),
        note: "Service notes\nSecond line".into(),
        status: "Posted".into(),
        imported: false,
        tax_override: None,
    })
    .unwrap();
    d.invoices.last().unwrap().id
}
fn purchase(d: &mut Data, net: i64, hst: i64, paid: bool) -> u64 {
    d.book_purchase(
        Expense {
            id: 0,
            vendor: "Scenario supplier".into(),
            category: "Parts".into(),
            date: "2027-01-01".into(),
            due: "2027-01-31".into(),
            net,
            hst,
            claimable: 100,
            paid,
            memo: "Purchase".into(),
            voided: false, customer: None, vehicle: None, invoice: None,
        },
        vec![PurchaseLine {
            expense: 0,
            description: "Parts".into(),
            category: "Parts".into(),
            net,
            hst,
            claimable: 100,
        }],
        "Bank account",
    )
    .unwrap()
}
fn balanced(d: &Data) {
    assert!(d
        .journal
        .iter()
        .all(|e| e.splits.iter().map(|s| s.1 as i128).sum::<i128>() == 0));
    assert_eq!(
        d.trial_balance("0000", "9999")
            .iter()
            .map(|r| r.2)
            .sum::<i64>(),
        0
    );
    d.validate().unwrap();
}
fn folder(name: &str) -> PathBuf {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("test-output")
        .join(format!(
            "{name}-{}",
            chrono::Local::now().timestamp_nanos_opt().unwrap()
        ));
    std::fs::create_dir_all(&p).unwrap();
    p
}
#[test]
fn unpaid_credit_reduces_ar_and_tax_without_cash() {
    let mut d = books();
    let id = sell(&mut d, "INV-A", 10000, "2027-01-01");
    d.credit_invoice(id, 5000, 650, "2027-01-02", "Returned half the work")
        .unwrap();
    assert_eq!(d.balance(&d.invoices[0]), 5650);
    assert_eq!(d.account("Accounts receivable", "0000", "9999"), 5650);
    assert_eq!(d.hst_activity("0000", "9999").0, 650);
    assert_eq!(d.customer_credit(1), 0);
    assert_eq!(d.account("Bank account", "0000", "9999"), 0);
    balanced(&d);
}
#[test]
fn paid_credit_can_be_applied_and_refunded_once() {
    let mut d = books();
    let id = sell(&mut d, "INV-A", 10000, "2027-01-01");
    d.pay(id, 11300, "Debit", "2027-01-01", "").unwrap();
    let credit = d
        .credit_invoice(id, 10000, 1300, "2027-01-02", "Return")
        .unwrap();
    assert_eq!(d.credit_available(credit), 11300);
    let next = sell(&mut d, "INV-B", 5000, "2027-01-03");
    d.apply_customer_funds("Credit", credit, next, 5650, "2027-01-03")
        .unwrap();
    assert_eq!(d.balance(&d.invoices[1]), 0);
    assert_eq!(d.credit_available(credit), 5650);
    d.refund_customer(
        "Credit",
        credit,
        5650,
        "Bank account",
        "2027-01-04",
        "Remaining refund",
    )
    .unwrap();
    assert_eq!(d.credit_available(credit), 0);
    assert!(d
        .refund_customer(
            "Credit",
            credit,
            1,
            "Bank account",
            "2027-01-05",
            "Duplicate"
        )
        .is_err());
    assert_eq!(d.account("Customer credits", "0000", "9999"), 0);
    assert_eq!(d.account("Accounts receivable", "0000", "9999"), 0);
    balanced(&d);
}
#[test]
fn deposit_settlement_and_refund_never_duplicate_receipts() {
    let mut d = books();
    let dep = d
        .take_deposit(
            1,
            15000,
            "E-transfer",
            "Bank account",
            "2027-01-01",
            "Future job",
        )
        .unwrap();
    assert_eq!(d.hst_activity("0000", "9999").0, 0);
    let id = sell(&mut d, "INV-A", 10000, "2027-01-02");
    d.apply_customer_funds("Deposit", dep, id, 11300, "2027-01-02")
        .unwrap();
    assert_eq!(d.paid(id), 11300);
    assert_eq!(d.deposit_available(dep), 3700);
    d.refund_customer("Deposit", dep, 3700, "Bank account", "2027-01-03", "Unused")
        .unwrap();
    assert_eq!(d.account("Bank account", "0000", "9999"), 11300);
    assert_eq!(d.account("Customer deposits", "0000", "9999"), 0);
    assert_eq!(d.balance(&d.invoices[0]), 0);
    balanced(&d);
}
#[test]
fn taxable_prepayment_reports_tax_once_across_periods() {
    let mut d = books();
    let dep = d
        .take_prepayment(
            1,
            5000,
            "Debit",
            "Bank account",
            "2027-01-01",
            "Advance consideration",
        )
        .unwrap();
    assert_eq!(d.tax_summary("2027-01-01", "2027-01-31").hst, 650);
    assert_eq!(d.tax_summary("2027-01-01", "2027-01-31").revenue, 5000);
    let id = sell(&mut d, "INV-A", 10000, "2027-02-01");
    d.apply_customer_funds("Deposit", dep, id, 5650, "2027-02-01")
        .unwrap();
    let feb = d.tax_summary("2027-02-01", "2027-02-28");
    assert_eq!((feb.revenue, feb.hst), (5000, 650));
    assert_eq!(d.tax_summary("0000", "9999").hst, 1300);
    assert_eq!(d.account("Customer deposits", "0000", "9999"), 0);
    assert_eq!(d.balance(&d.invoices[0]), 5650);
    balanced(&d);
}
#[test]
fn refunded_prepayment_reverses_only_its_remaining_tax() {
    let mut d = books();
    let dep = d
        .take_prepayment(1, 5310, "Debit", "Bank account", "2027-01-01", "")
        .unwrap();
    d.refund_customer("Deposit", dep, 1, "Bank account", "2027-01-02", "Partial")
        .unwrap();
    d.refund_customer(
        "Deposit",
        dep,
        5999,
        "Bank account",
        "2027-01-03",
        "Remainder",
    )
    .unwrap();
    assert_eq!(d.deposit_available(dep), 0);
    assert_eq!(d.hst_activity("0000", "9999").0, 0);
    assert_eq!(d.account("Customer deposits", "0000", "9999"), 0);
    assert_eq!(d.account("Bank account", "0000", "9999"), 0);
    balanced(&d);
}
#[test]
fn cash_rounding_settles_exact_invoice_and_posts_difference() {
    let mut d = books();
    d.settings.cash_round = true;
    let id = sell(&mut d, "INV-A", 10001, "2027-01-01");
    d.pay(id, 11301, "Cash", "2027-01-01", "").unwrap();
    assert_eq!(d.balance(&d.invoices[0]), 0);
    assert_eq!(d.received(&d.payments[0]), 11300);
    assert_eq!(d.account("Cash on hand", "0000", "9999"), 11300);
    assert_eq!(d.account("Cash rounding", "0000", "9999"), 1);
    balanced(&d);
}
#[test]
fn different_customers_cannot_spend_each_others_deposits() {
    let mut d = books();
    d.customers.push(Customer {
        id: 2,
        name: "Other customer".into(),
        vehicles: vec![Vehicle::default()],
        ..Default::default()
    });
    let id = sell(&mut d, "INV-A", 10000, "2027-01-01");
    let dep = d
        .take_deposit(2, 10000, "Debit", "Bank account", "2027-01-01", "")
        .unwrap();
    assert!(d
        .apply_customer_funds("Deposit", dep, id, 100, "2027-01-01")
        .is_err());
    balanced(&d);
}
#[test]
fn partial_bill_payments_and_supplier_returns_clear_payables() {
    let mut d = books();
    let id = purchase(&mut d, 10000, 1300, false);
    d.pay_bill(id, 5000, "Bank account", "2027-01-02").unwrap();
    d.return_purchase(id, 5000, 650, "2027-01-03", "Parts return")
        .unwrap();
    assert_eq!(d.bill_balance(&d.expenses[0]), 650);
    d.pay_bill(id, 650, "Bank account", "2027-01-04").unwrap();
    assert!(d.pay_bill(id, 1, "Bank account", "2027-01-04").is_err());
    assert_eq!(d.account("Accounts payable", "0000", "9999"), 0);
    assert_eq!(d.hst_activity("0000", "9999").1, 650);
    balanced(&d);
}
#[test]
fn reversing_a_supplier_payment_reopens_the_bill() {
    let mut d = books();
    let id = purchase(&mut d, 10_000, 1_300, false);
    d.pay_bill(id, 5_000, "Bank account", "2027-01-02").unwrap();
    let payment = d.journal.len() - 1;
    assert_eq!(d.bill_balance(&d.expenses[0]), 6_300);
    d.reverse_journal(payment, "2027-01-03", "Payment entered in error").unwrap();
    assert_eq!(d.bill_balance(&d.expenses[0]), 11_300);
    assert_eq!(d.account("Accounts payable", "0000", "9999"), -11_300);
    balanced(&d);
}

#[test]
fn supplier_credit_can_pay_a_different_bill() {
    let mut d = books();
    let first = purchase(&mut d, 10000, 1300, true);
    d.return_purchase(first, 10000, 1300, "2027-01-02", "All parts returned")
        .unwrap();
    let credit = d.ops.vendor_credits[0].id;
    let second = purchase(&mut d, 5000, 650, false);
    d.apply_vendor_credit(credit, second, 5650, "2027-01-03")
        .unwrap();
    assert_eq!(d.bill_balance(&d.expenses[1]), 0);
    assert_eq!(d.vendor_credit_available(credit), 5650);
    d.vendor_refund(credit, 5650, "Bank account", "2027-01-04")
        .unwrap();
    assert_eq!(d.vendor_credit_available(credit), 0);
    assert_eq!(d.account("Vendor credits", "0000", "9999"), 0);
    balanced(&d);
}
#[test]
fn purchase_lines_preserve_partial_itcs() {
    let mut d = books();
    let e = Expense {
        id: 0,
        vendor: "Supplier".into(),
        category: "Meals".into(),
        date: "2027-01-01".into(),
        due: "2027-01-01".into(),
        net: 0,
        hst: 0,
        claimable: 0,
        paid: true,
        memo: String::new(),
        voided: false, customer: None, vehicle: None, invoice: None,
    };
    d.book_purchase(
        e,
        vec![
            PurchaseLine {
                expense: 0,
                description: "Meal".into(),
                category: "Meals".into(),
                net: 10000,
                hst: 1300,
                claimable: 50,
            },
            PurchaseLine {
                expense: 0,
                description: "Parts".into(),
                 category: "Parts".into(),
                net: 10000,
                hst: 1300,
                claimable: 100,
            },
        ],
        "Bank account",
    )
    .unwrap();
    assert_eq!(d.account("HST recoverable", "0000", "9999"), 1950);
    assert_eq!(d.costs("0000", "9999"), 20650);
    balanced(&d);
}
#[test]
fn recurring_bills_and_depreciation_are_idempotent() {
    let mut d = books();
    let id = d.id();
    d.ops.recurring.push(Recurring {
        id,
        vendor: "Rent vendor".into(),
        category: "Rent".into(),
        net: 100000,
        hst: 13000,
        claimable: 100,
        next_date: "2027-01-31".into(),
        months: 1,
        enabled: true,
        ..Default::default()
    });
    d.generate_recurring(id, "2027-02-01").unwrap();
    assert!(d.generate_recurring(id, "2027-02-01").is_err());
    assert_eq!(d.ops.recurring[0].next_date, "2027-02-28");
    d.acquire_asset(
        Asset {
            id: 0,
            name: "Lift".into(),
            date: "2027-01-01".into(),
            cost: 12000,
            residual: 2000,
            months: 2,
            posted_months: vec![],
        },
        1560,
        "Bank account",
    )
    .unwrap();
    let asset = d.ops.assets[0].id;
    d.depreciate(asset, "2027-03-01").unwrap();
    let len = d.journal.len();
    d.depreciate(asset, "2027-04-01").unwrap();
    assert_eq!(d.journal.len(), len);
    assert_eq!(
        d.account("Accumulated depreciation", "0000", "9999"),
        -10000
    );
    assert_eq!(d.account("Depreciation", "0000", "9999"), 10000);
    balanced(&d);
}
#[test]
fn monthly_interest_compounds_and_never_repeats() {
    let mut d = books();
    let id = sell(&mut d, "INV-A", 10000, "2027-01-01");
    d.settings.grace = 0;
    d.ops.interest_enabled = true;
    d.ops.interest_approved = true;
    d.ops.interest_auto_post = true;
    assert_eq!(d.propose_interest("2027-03-01").unwrap(), 2);
    assert_eq!(d.ops.interest[0].amount, 170);
    assert_eq!(d.ops.interest[1].amount, 172);
    assert_eq!(d.propose_interest("2027-03-01").unwrap(), 0);
    assert_eq!(d.interest_due(id), 342);
    let charge = d.ops.interest[0].id;
    d.pay_interest(charge, 170, "Bank account", "2027-03-02")
        .unwrap();
    assert_eq!(d.interest_due(id), 172);
    let statement = crate::statement::Statement::new(&d, 1, None, "2027-03-01", "2027-03-02");
    assert!(statement.items.iter().filter(|item| item.kind == "Interest")
        .flat_map(|item| &item.applications).any(|a| a.date == "2027-03-02" && a.amount == 170));
    balanced(&d);
}
#[test]
fn imported_jobs_and_old_invoices_never_accrue_default_interest() {
    let mut d = books();
    sell(&mut d, "OLD", 10000, "2026-12-01");
    let id = sell(&mut d, "IMPORTED", 10000, "2027-01-01");
    d.invoices.iter_mut().find(|i| i.id == id).unwrap().imported = true;
    d.ops.interest_enabled = true;
    d.ops.interest_approved = true;
    d.ops.interest_auto_post = true;
    assert_eq!(d.propose_interest("2027-06-01").unwrap(), 0);
    balanced(&d);
}
#[test]
fn tax_adjustments_and_remittance_have_distinct_reporting() {
    let mut d = books();
    sell(&mut d, "INV-A", 10000, "2027-01-01");
    d.tax_adjust("104", 200, "2027-01-02", "Correction")
        .unwrap();
    d.tax_adjust("107", 50, "2027-01-03", "Supported deduction")
        .unwrap();
    let r = d.tax_summary("2027-01-01", "2027-01-31");
    assert_eq!(r.net, 1450);
    d.tax_remit(1450, "Bank account", "2027-02-01", false, "Return paid")
        .unwrap();
    assert_eq!(d.hst_activity("0000", "9999"), (1300, 0, 0));
    d.save_tax_return(r.clone()).unwrap();
    assert!(d.save_tax_return(r).is_err());
    let original_id = d.ops.tax_returns[0].id;
    let mut amendment = d.tax_summary("2027-01-01", "2027-01-31");
    amendment.amends = Some(original_id);
    amendment.amendment_reason = "Corrected purchase tax support".into();
    d.save_tax_return(amendment).unwrap();
    assert_eq!(d.ops.tax_returns.len(), 2);
    assert_eq!(d.ops.tax_returns[1].amends, Some(original_id));
    let duplicate_amendment = d.ops.tax_returns[1].clone();
    assert!(d.save_tax_return(duplicate_amendment).is_err());
    balanced(&d);
}
#[test]
fn bank_matching_and_reconciliation_cannot_duplicate_entries() {
    let mut d = books();
    let id = sell(&mut d, "INV-A", 10000, "2027-01-01");
    d.pay(id, 11300, "Debit", "2027-01-02", "").unwrap();
    let idx = d.journal.len() - 1;
    let row = BankRow {
        id: 0,
        account: "Bank account".into(),
        date: "2027-01-02".into(),
        description: "Debit receipt".into(),
        amount: 11300,
        fingerprint: "bank-unique-1".into(),
        matched: None,
    };
    assert_eq!(d.import_bank(vec![row.clone()]).unwrap(), 1);
    assert_eq!(d.import_bank(vec![row]).unwrap(), 0);
    let rid = d.ops.bank_rows[0].id;
    d.match_bank(rid, idx).unwrap();
    assert!(d.categorize_bank(rid, "Other revenue").is_err());
    assert!(d
        .reconcile("Bank account", "2027-01-31", 0, 11301, vec![idx])
        .is_err());
    d.reconcile("Bank account", "2027-01-31", 0, 11300, vec![idx])
        .unwrap();
    let reconciliation_id = d.ops.reconciliations[0].id;
    assert!(d.unmatch_bank(rid, "Fix incorrect match").is_err());
    assert!(d
        .reverse_reconciliation(reconciliation_id, "  ")
        .is_err());
    d.reverse_reconciliation(reconciliation_id, "Statement was imported incorrectly")
        .unwrap();
    assert!(d.unmatch_bank(rid, "  ").is_err());
    d.unmatch_bank(rid, "Ledger entry was not the statement transaction")
        .unwrap();
    assert_eq!(d.ops.bank_rows[0].matched, None);
    d.match_bank(rid, idx).unwrap();
    d.reconcile("Bank account", "2027-02-28", 11300, 22600, vec![idx])
        .unwrap();
    assert!(d.ops.reconciliations[0].reversed);
    assert!(!d.ops.reconciliations[1].reversed);
    assert!(d
        .reverse_reconciliation(reconciliation_id, "Reverse old statement")
        .is_err());
    assert!(d.unmatch_bank(rid, "Try to undo active reconciliation").is_err());
    balanced(&d);
}
#[test]
fn import_preview_reports_bad_rows_without_mutating_books() {
    let mut d = books();
    let table = CsvTable {
        headers: vec!["Name".into(), "Email".into()],
        rows: vec![
            vec!["New customer".into(), "new@example.com".into()],
            vec![String::new(), "missing-name@example.com".into()],
        ],
    };
    let mapping = suggested(&table);
    let original_count = d.customers.len();

    let preview = preview_import_rows(
        &d,
        &table,
        &mapping,
        "Customers",
        "2027-01-01",
        "%Y-%m-%d",
        "Bank account",
    )
    .unwrap();

    assert_eq!(preview.added, 1);
    assert_eq!(preview.row_errors, vec!["Row 3: Map the customer name column"]);
    assert_eq!(d.customers.len(), original_count);
    assert!(import_rows(
        &mut d,
        &table,
        &mapping,
        "Customers",
        "2027-01-01",
        "%Y-%m-%d",
        "Bank account",
    )
    .is_err());
    assert_eq!(d.customers.len(), original_count);
}
#[test]
fn cashflow_transfer_has_no_revenue_or_expense() {
    let mut d = books();
    d.opening_balance("Bank account", 10000, "2027-01-01", "Opening")
        .unwrap();
    d.transfer("Bank account", "Cash on hand", 5000, "2027-01-02", "Float")
        .unwrap();
    assert_eq!(d.cash_flow("2027-01-02", "2027-01-02"), (0, 0, 0));
    assert_eq!(d.revenue("0000", "9999"), 0);
    assert_eq!(d.costs("0000", "9999"), 0);
    balanced(&d);
}
#[test]
fn period_lock_is_enforced_at_the_ledger() {
    let mut d = books();
    d.settings.lock_date = "2027-01-31".into();
    assert!(d
        .transfer("Bank account", "Cash on hand", 100, "2027-01-01", "Closed")
        .is_err());
    assert!(d.journal.is_empty());
    d.ops.allow_locked = true;
    d.transfer(
        "Bank account",
        "Cash on hand",
        100,
        "2027-01-01",
        "Approved",
    )
    .unwrap();
    balanced(&d);
}
#[test]
fn changing_rates_and_contacts_does_not_rewrite_posted_print_details() {
    let mut d = books();
    d.ops.rates.push(Rate {
        date: "2027-02-01".into(),
        bps: 1400,
    });
    let id = sell(&mut d, "INV-A", 10000, "2027-01-01");
    assert_eq!(d.invoices[0].hst(), 1300);
    d.customers[0].name = "Changed customer".into();
    d.settings.shop = "Changed shop".into();
    let snapshot = d.ops.snapshots.iter().find(|s| s.invoice == id).unwrap();
    assert_eq!(snapshot.customer.name, "Scenario customer");
    assert_eq!(snapshot.settings.shop, "Maple Street Auto");
    let dir = folder("print");
    crate::pdf::invoice(&d, &d.invoices[0], &dir.join("invoice.pdf")).unwrap();
    assert_eq!(d.tax_rate("2027-02-01"), 1400);
}
#[test]
fn separate_companies_survive_switching_without_mixing_books() {
    let root = folder("companies");
    let mut registry = Companies::load(root.clone()).unwrap();
    let a = registry
        .create("Company A", "Sole proprietor", None)
        .unwrap();
    let (sa, mut da) = registry.set_active(&a).unwrap();
    da.opening_balance("Bank account", 12345, "2027-01-01", "A")
        .unwrap();
    sa.save(&da).unwrap();
    let b = registry
        .create("Company B", "Corporation", Some(&da))
        .unwrap();
    let (_, db) = registry.set_active(&b).unwrap();
    assert_eq!(db.account("Bank account", "0000", "9999"), 0);
    let (_, da) = registry.set_active(&a).unwrap();
    assert_eq!(da.account("Bank account", "0000", "9999"), 12345);
    let registry = Companies::load(root).unwrap();
    assert_eq!(registry.active, a);
    assert_eq!(registry.companies.len(), 3);
}
#[test]
fn stale_windows_cannot_overwrite_company_changes() {
    let p = folder("concurrency").join("books.sqlite");
    let first = Store::open(p.clone()).unwrap();
    first.save(&books()).unwrap();
    let second = Store::open(p).unwrap();
    let mut stale = second.load().unwrap().unwrap();
    let mut fresh = first.load().unwrap().unwrap();
    fresh.settings.shop = "Fresh change".into();
    first.save(&fresh).unwrap();
    stale.settings.shop = "Stale change".into();
    assert!(second.save(&stale).unwrap_err().contains("Another window"));
    assert_eq!(first.load().unwrap().unwrap().settings.shop, "Fresh change");
}
#[test]
fn backups_restore_all_operational_records_and_attachments() {
    let dir = folder("backup");
    let s = Store::open(dir.join("books.sqlite")).unwrap();
    let mut d = books();
    sell(&mut d, "INV-A", 10000, "2027-01-01");
    d.take_deposit(1, 1000, "Cash", "Cash on hand", "2027-01-01", "")
        .unwrap();
    std::fs::create_dir_all(dir.join("receipts")).unwrap();
    std::fs::write(dir.join("receipts/sample.png"), b"fixture image bytes").unwrap();
    s.save(&d).unwrap();
    let destination = dir.join("selected backup location");
    let backup = s.backup_in(&destination).unwrap();
    assert_eq!(backup.parent(), Some(destination.as_path()));
    assert!(backup
        .with_extension("receipts")
        .join("sample.png")
        .exists());
    let restored = Store::read_backup(&backup).unwrap();
    assert_eq!(restored.ops.deposits.len(), 1);
    assert_eq!(restored.ops.snapshots.len(), 1);
    balanced(&restored);
}
#[test]
fn encrypted_backup_roundtrips_and_rejects_wrong_password() {
    let dir = folder("encrypted");
    let input = dir.join("sample.sqlite");
    let encrypted = dir.join("sample.enc");
    let restored = dir.join("restored.sqlite");
    Store::open(input.clone()).unwrap().save(&Data::default()).unwrap();
    encrypt_backup(&input, &encrypted, "correct-test-password", false).unwrap();
    assert_ne!(
        std::fs::read(&input).unwrap(),
        std::fs::read(&encrypted).unwrap()
    );
    encrypt_backup(&encrypted, &restored, "correct-test-password", true).unwrap();
    assert_eq!(
        std::fs::read(input).unwrap(),
        std::fs::read(restored).unwrap()
    );
    assert!(encrypt_backup(&encrypted, &dir.join("wrong"), "wrong-test-password", true).is_err());
    assert!(!dir.join("wrong").exists());
    let invalid = dir.join("invalid.sqlite");
    std::fs::write(&invalid, b"not a company database").unwrap();
    encrypt_backup(&invalid, &encrypted, "correct-test-password", false).unwrap();
    assert!(encrypt_backup(&encrypted, &dir.join("invalid-restored"), "correct-test-password", true).is_err());
    assert!(!dir.join("invalid-restored").exists());
}
#[test]
fn csv_quotes_newlines_and_migration_keep_original_memos() {
    let t=parse_csv("Invoice,Customer,Date,Subtotal,HST,Memo\r\nQ-1,Customer,2026-12-01,100.00,13.00,\"VIN uncertain, preserve\nsecond line\"\r\n").unwrap();
    assert_eq!(t.rows[0][5], "VIN uncertain, preserve\nsecond line");
    let mut d = books();
    let m = suggested(&t);
    let out = import_rows(
        &mut d,
        &t,
        &m,
        "Historical invoices",
        "2027-01-01",
        "%Y-%m-%d",
        "Bank account",
    )
    .unwrap();
    assert_eq!(out.added, 1);
    assert!(d.journal.is_empty());
    assert_eq!(d.invoices[0].status, "History");
    assert_eq!(d.invoices[0].total(), 11300);
    assert!(d.invoices[0].note.contains("second line"));
    assert!(import_rows(
        &mut d,
        &t,
        &m,
        "Historical invoices",
        "2027-01-01",
        "%Y-%m-%d",
        "Bank account"
    )
    .is_err());
}
#[test]
fn import_preview_reports_each_invalid_row_without_mutating_books() {
    let table = parse_csv(
        "Name,Email\nPreview customer,preview@example.com\n,missing-name@example.com\n",
    )
    .unwrap();
    let mapping = suggested(&table);
    let mut d = books();
    let original_customers = d.customers.len();
    let result = preview_import_rows(
        &d,
        &table,
        &mapping,
        "Customers",
        "2027-01-01",
        "%Y-%m-%d",
        "Bank account",
    )
    .unwrap();
    assert_eq!(result.added, 1);
    assert_eq!(result.row_errors, vec!["Row 3: Map the customer name column"]);
    assert_eq!(d.customers.len(), original_customers);
    assert!(import_rows(
        &mut d,
        &table,
        &mapping,
        "Customers",
        "2027-01-01",
        "%Y-%m-%d",
        "Bank account",
    )
    .is_err());
    assert_eq!(d.customers.len(), original_customers);
}
#[test]
fn opening_receivables_do_not_inflate_current_revenue() {
    let t = parse_csv(
        "Invoice,Customer,Open balance,Memo\nOLD-1,Scenario customer,100.00,Unpaid at cutoff\n",
    )
    .unwrap();
    let m = suggested(&t);
    let mut d = books();
    import_rows(
        &mut d,
        &t,
        &m,
        "Opening receivables",
        "2027-01-01",
        "%Y-%m-%d",
        "Bank account",
    )
    .unwrap();
    assert_eq!(d.customer_due(1), 10000);
    assert_eq!(d.revenue("0000", "9999"), 0);
    assert_eq!(d.hst_activity("0000", "9999").0, 0);
    balanced(&d);
}
#[test]
fn email_mime_encodes_attachment_without_header_injection() {
    let dir = folder("mail");
    let file = dir.join("invoice.pdf");
    std::fs::write(&file, b"PDF fixture").unwrap();
    let mime = email_mime(
        "shop@example.com",
        "customer@example.com",
        "Invoice — café",
        "Attached",
        &file,
    )
    .unwrap();
    let text = String::from_utf8(mime).unwrap();
    assert!(text.contains(&base64(b"PDF fixture")));
    assert!(email_mime(
        "shop@example.com",
        "customer@example.com\r\nBcc:other@example.com",
        "Invoice",
        "Body",
        &file
    )
    .is_err());
    assert_eq!(base64(b"f"), "Zg==");
    assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    assert_eq!(html_escape("<script>&\""), "&lt;script&gt;&amp;&quot;");
}
#[test]
fn monthly_backup_schedule_catches_missed_months() {
    assert_eq!(
        monthly_backup_due("2026-11", "2027-01-01", 5),
        Some("2026-12".into())
    );
    assert_eq!(monthly_backup_due("2026-12", "2027-01-04", 5), None);
    assert_eq!(
        monthly_backup_due("2026-12", "2027-01-05", 5),
        Some("2027-01".into())
    );
    assert_eq!(monthly_backup_due("2027-01", "2027-01-31", 5), None);
}

#[test]
fn split_purchase_defaults_preserve_legacy_postings() {
    let legacy = "Parts & supplies";
    let expense_class = |data: &Data, name: &str, class: &str| {
        data.ops.accounts.iter().any(|a| a.name == name && a.kind == "Expense"
            && a.reporting_class() == class)
    };
    let mut d = books();
    assert!(expense_class(&d, "Parts", "COGS"));
    assert!(expense_class(&d, "Supplies", "SG&A"));
    assert!(!d.ops.accounts.iter().any(|a| a.name == legacy));

    d.rename_account("Parts", legacy).unwrap();
    d.ops.accounts.retain(|a| a.name != "Supplies");
    // Simulate books from before Parts was a standard account.
    let mut saved = serde_json::to_value(&d).unwrap();
    saved["ops"].as_object_mut().unwrap().remove("renamed_chart_defaults");
    let mut d: Data = serde_json::from_value(saved).unwrap();
    d.post("2027-01-01", "Legacy purchase", "Existing cost", vec![
        (legacy.into(), 10_000), ("Bank account".into(), -10_000),
    ]).unwrap();
    d.normalize();
    assert!(expense_class(&d, "Parts", "COGS"));
    assert!(expense_class(&d, "Supplies", "SG&A"));
    assert!(expense_class(&d, legacy, "COGS"));
    assert_eq!(d.account(legacy, "0000", "9999"), 10_000);
    assert_eq!(d.account("Parts", "0000", "9999"), 0);
}

#[test]
fn renaming_an_account_preserves_posted_purchase_history() {
    let mut d = books();
    let id = purchase(&mut d, 10000, 1300, false);
    let before = d.account("Parts", "0000", "9999");

    d.rename_account("Parts", "Direct parts").unwrap();

    assert_eq!(d.account("Direct parts", "0000", "9999"), before);
    assert!(d.journal.iter().flat_map(|entry| &entry.splits).any(|(account, _)| account == "Direct parts"));
    assert!(d.ops.purchase_lines.iter().any(|line| line.expense == id && line.category == "Direct parts"));
    assert!(d.ops.accounts.iter().any(|account| account.name == "Direct parts" && account.reporting_class() == "COGS"));
    balanced(&d);
}

#[test]
fn full_mixed_purchase_return_reverses_each_cost_account() {
    let mut d = books();
    let e = Expense {
        id: 0,
        vendor: "Supplier".into(),
        category: "Meals".into(),
        date: "2027-01-01".into(),
        due: "2027-01-01".into(),
        net: 0,
        hst: 0,
        claimable: 0,
        paid: true,
        memo: String::new(),
        voided: false, customer: None, vehicle: None, invoice: None,
    };
    let id = d
        .book_purchase(
            e,
            vec![
                PurchaseLine {
                    expense: 0,
                    description: "Meal".into(),
                    category: "Meals".into(),
                    net: 10000,
                    hst: 1300,
                    claimable: 50,
                },
                PurchaseLine {
                    expense: 0,
                    description: "Part".into(),
                     category: "Parts".into(),
                    net: 10000,
                    hst: 1300,
                    claimable: 100,
                },
            ],
            "Bank account",
        )
        .unwrap();
    d.return_purchase(id, 20000, 2600, "2027-01-02", "Entire purchase returned")
        .unwrap();
    assert_eq!(d.account("Meals", "0000", "9999"), 0);
    assert_eq!(d.account("Parts", "0000", "9999"), 0);
    assert_eq!(d.account("HST recoverable", "0000", "9999"), 0);
    balanced(&d);
}
#[test]
fn bank_csv_keeps_repeated_real_transactions_in_the_same_file() {
    let t=parse_csv("Date,Description,Amount\n2027-01-01,Same supplier,-10.00\n2027-01-01,Same supplier,-10.00\n").unwrap();
    let mut d = books();
    let m = suggested(&t);
    let result = import_rows(
        &mut d,
        &t,
        &m,
        "Bank transactions",
        "2027-01-01",
        "%Y-%m-%d",
        "Bank account",
    )
    .unwrap();
    assert_eq!(result.added, 2);
    assert_eq!(d.ops.bank_rows.len(), 2);
    assert_ne!(
        d.ops.bank_rows[0].fingerprint,
        d.ops.bank_rows[1].fingerprint
    );
}

#[test]
fn party_payment_terms_override_separate_company_defaults() {
    let mut d = books();
    d.ops.default_customer_terms_id = Some(4); // Net 30
    d.ops.default_vendor_terms_id = Some(3); // Net 15
    assert_eq!(d.customer_due_date(1, "2027-01-01"), "2027-01-31");
    assert_eq!(
        d.vendor_due_date("Unknown supplier", "2027-01-01"),
        "2027-01-16"
    );

    d.customers[0].payment_terms_id = Some(1); // Due on receipt
    d.ops.vendors.push(Vendor {
        id: 50,
        name: "Extended supplier".into(),
        payment_terms_id: Some(6), // Net 60
        ..Default::default()
    });
    assert_eq!(d.customer_due_date(1, "2027-01-01"), "2027-01-01");
    assert_eq!(
        d.vendor_due_date("Extended supplier", "2027-01-01"),
        "2027-03-02"
    );
}

#[test]
fn older_company_payment_days_migrate_to_named_defaults() {
    let mut value = serde_json::to_value(Data::default()).unwrap();
    let ops = value["ops"].as_object_mut().unwrap();
    ops.insert("default_terms".into(), serde_json::json!(30));
    ops.remove("payment_terms");
    ops.remove("default_customer_terms_id");
    ops.remove("default_vendor_terms_id");
    ops.remove("invoice_events");
    let mut restored: Data = serde_json::from_value(value).unwrap();
    restored.normalize();
    assert_eq!(restored.customer_terms_days(0), 30);
    assert_eq!(restored.vendor_terms_days(""), 30);
}

#[test]
fn correcting_a_posted_invoice_keeps_versions_and_balanced_entries() {
    let mut d = books();
    let id = sell(&mut d, "INV-CORRECT", 10000, "2027-01-01");
    let original = d
        .invoices
        .iter()
        .find(|invoice| invoice.id == id)
        .unwrap()
        .clone();
    let mut corrected = original.clone();
    corrected.lines[0].price = 12000;
    corrected.note = "Corrected customer-approved scope".into();

    d.correct_invoice(id, corrected, "2027-01-02", "Added approved service")
        .unwrap();

    let current = d.invoices.iter().find(|invoice| invoice.id == id).unwrap();
    assert_eq!(current.lines[0].price, 12000);
    let events = d
        .ops
        .invoice_events
        .iter()
        .filter(|event| event.invoice == id)
        .collect::<Vec<_>>();
    assert!(events
        .iter()
        .any(|event| event.action == "Posted" && event.snapshot.lines[0].price == 10000));
    assert!(events
        .iter()
        .any(|event| event.action == "Corrected" && event.snapshot.lines[0].price == 12000));
    assert_eq!(
        d.account("Accounts receivable", "0000", "9999"),
        current.total()
    );
    balanced(&d);
}

#[test]
fn correcting_a_posted_invoice_does_not_require_a_reason() {
    let mut d = books();
    let id = sell(&mut d, "INV-CORRECT-NO-REASON", 10000, "2027-01-01");
    let mut corrected = d.invoices.iter().find(|invoice| invoice.id == id).unwrap().clone();
    corrected.lines[0].price = 11000;

    d.correct_invoice(id, corrected, "2027-01-02", "  ").unwrap();

    let corrected_event = d.ops.invoice_events.iter()
        .find(|event| event.invoice == id && event.action == "Corrected")
        .unwrap();
    assert!(corrected_event.reason.is_empty());
    let correction = &d.ops.invoice_corrections[0];
    assert!(correction.reason.is_empty());
    assert_eq!(d.journal[1].memo, "Correction credit memo · INV-CORRECT-NO-REASON");
    assert_eq!(d.journal[2].memo, "Corrected invoice · INV-CORRECT-NO-REASON");
    assert_eq!(d.journal[1].reference, correction.credit_memo);
    assert_eq!(d.journal[2].reference, correction.replacement);
    balanced(&d);
}

#[test]
fn invoice_lines_post_to_the_configured_revenue_accounts() {
    let mut d = books();
    sell(&mut d, "INV-SEED", 10000, "2027-01-01");
    d.rename_account("Parts revenue", "Components revenue").unwrap();
    let mut invoice = d.invoices[0].clone();
    invoice.id = 0;
    invoice.number = "INV-MIXED-REVENUE".into();
    invoice.lines[0].category = "Labour".into();
    invoice.lines.push(Line {
        description: "Part".into(),
        category: "Parts".into(),
        qty: 1,
        price: 5000,
        taxable: true,
        hours: 0,
        employee: String::new(),
        vehicle: None,
        service_package: None,
    });
    invoice.discount = 1000;

    d.issue(invoice).unwrap();

    let splits = d.journal.iter()
        .find(|entry| entry.reference == "INV-MIXED-REVENUE")
        .unwrap()
        .splits.clone();
    assert!(splits.iter().any(|(account, amount)| account == "Service revenue" && *amount == -9334));
    assert!(splits.iter().any(|(account, amount)| account == "Components revenue" && *amount == -4666));
    let invoice_id = d.invoices.iter().find(|invoice| invoice.number == "INV-MIXED-REVENUE").unwrap().id;
    d.credit_invoice(invoice_id, 14000, 1820, "2027-01-02", "Full credit").unwrap();
    let credit = d.journal.iter().find(|entry| entry.reference.starts_with("CR-")).unwrap();
    assert!(credit.splits.iter().any(|(account, amount)| account == "Service revenue" && *amount == 9334));
    assert!(credit.splits.iter().any(|(account, amount)| account == "Components revenue" && *amount == 4666));
    balanced(&d);
}

#[test]
fn paid_invoice_can_be_corrected_without_losing_its_payment() {
    let mut d = books();
    let id = sell(&mut d, "INV-PAID-CORRECTION", 10000, "2027-01-01");
    d.pay(id, 1000, "Debit", "2027-01-02", "PAY-1").unwrap();
    let mut corrected = d
        .invoices
        .iter()
        .find(|invoice| invoice.id == id)
        .unwrap()
        .clone();
    corrected.lines[0].price = 12000;

    d.correct_invoice(id, corrected, "2027-01-03", "Updated approved work")
        .unwrap();

    let current = d.invoices.iter().find(|invoice| invoice.id == id).unwrap();
    assert_eq!(d.paid(id), 1000);
    assert_eq!(
        d.account("Accounts receivable", "0000", "9999"),
        current.total() - 1000
    );
    balanced(&d);
}

#[test]
fn invoice_correction_moves_cash_overpayment_to_customer_deposit() {
    let mut d = books();
    let id = sell(&mut d, "INV-CORRECTION-OVERPAY", 10000, "2027-01-01");
    d.pay(id, 11300, "Debit", "2027-01-02", "PAY-FULL").unwrap();
    let mut corrected = d.invoices.iter().find(|invoice| invoice.id == id).unwrap().clone();
    corrected.lines[0].price = 5000;

    d.correct_invoice(id, corrected, "2027-01-03", "Reduced approved scope")
        .unwrap();

    assert_eq!(d.account("Accounts receivable", "0000", "9999"), 0);
    assert_eq!(d.paid(id), 5650);
    assert_eq!(
        d.balance(d.invoices.iter().find(|invoice| invoice.id == id).unwrap()),
        0
    );
    assert!(d.ops.deposits.iter().any(|deposit| {
        deposit.kind == "Correction credit"
            && deposit.correction_invoice == Some(id)
            && deposit.amount == 5650
    }));
    assert!(d.journal.iter().any(|entry| {
        entry.memo == "Move invoice correction overpayment to customer deposit"
    }));
    assert_eq!(d.payments[0].reference, "PAY-FULL");
    assert_eq!(d.account("Bank account", "0000", "9999"), 11300);
    assert_eq!(d.ops.invoice_corrections[0].fund_adjustments, vec![d.journal[4].reference.clone()]);
    assert!(d.journal[2..].iter().all(|entry| entry.reference != "INV-CORRECTION-OVERPAY"));
    assert_eq!(d.customer_credit(1), 0);
    balanced(&d);
}

#[test]
fn invoice_correction_releases_excess_applied_customer_credit() {
    let mut d = books();
    let source = sell(&mut d, "INV-CREDIT-SOURCE", 10000, "2027-01-01");
    d.pay(source, 11300, "Debit", "2027-01-02", "PAY-CREDIT").unwrap();
    let credit = d
        .credit_invoice(source, 10000, 1300, "2027-01-03", "Full credit")
        .unwrap();
    let target = sell(&mut d, "INV-CREDIT-TARGET", 10000, "2027-01-04");
    d.apply_customer_funds("Credit", credit, target, 11300, "2027-01-04")
        .unwrap();
    let mut corrected = d
        .invoices
        .iter()
        .find(|invoice| invoice.id == target)
        .unwrap()
        .clone();
    corrected.lines[0].price = 5000;

    d.correct_invoice(target, corrected, "2027-01-05", "Reduced approved scope")
        .unwrap();

    assert_eq!(d.credit_available(credit), 5650);
    assert_eq!(d.credit_applied(target), 5650);
    assert_eq!(d.account("Accounts receivable", "0000", "9999"), 0);
    assert!(d.journal.iter().any(|entry| {
        entry.memo == format!("Release applied customer credit CR-{credit}")
    }));
    balanced(&d);
}

#[test]
fn invoice_correction_releases_excess_applied_customer_deposit() {
    let mut d = books();
    let deposit = d
        .take_deposit(1, 15000, "E-transfer", "Bank account", "2027-01-01", "Future job")
        .unwrap();
    let target = sell(&mut d, "INV-DEPOSIT-TARGET", 10000, "2027-01-02");
    d.apply_customer_funds("Deposit", deposit, target, 11300, "2027-01-02")
        .unwrap();
    let mut corrected = d
        .invoices
        .iter()
        .find(|invoice| invoice.id == target)
        .unwrap()
        .clone();
    corrected.lines[0].price = 5000;

    d.correct_invoice(target, corrected, "2027-01-03", "Reduced approved scope")
        .unwrap();

    assert_eq!(d.deposit_available(deposit), 9350);
    assert_eq!(d.paid(target), 5650);
    assert_eq!(d.account("Accounts receivable", "0000", "9999"), 0);
    assert!(d.ops.deposit_allocations.iter().any(|allocation| {
        allocation.source == deposit && allocation.invoice == target && allocation.amount == -5650
    }));
    assert!(d.journal.iter().any(|entry| {
        entry.memo == format!("Release applied customer deposit DEP-{deposit}")
    }));
    balanced(&d);
}

#[test]
fn invoice_correction_links_unique_postings_and_reverses_the_actual_previous_sale() {
    use crate::records::{self, Target};

    let mut d = books();
    let id = sell(&mut d, "INV-CORRECTION-CHAIN", 10000, "2027-01-01");
    let original = d.invoices[0].clone();
    // An existing manual reference must not be reused, even with different case.
    d.post("2027-01-01", &format!("cm-{}", d.next + 1), "Existing reference", vec![]).unwrap();
    let history = serde_json::to_value(&d.journal).unwrap();
    let mut revised = original.clone();
    revised.lines[0].price = 8000;
    revised.lines[0].category = "Parts".into();
    d.correct_invoice(id, revised, "2027-01-02", "Changed scope").unwrap();
    assert_eq!(serde_json::to_value(&d.journal[..2]).unwrap(), history);
    assert_ne!(d.journal[2].reference.to_ascii_lowercase(), d.journal[1].reference);
    let first = d.ops.invoice_corrections[0].clone();
    assert_eq!(first.reversed_reference, original.number);

    let mut d: Data = serde_json::from_value(serde_json::to_value(&d).unwrap()).unwrap();
    d.normalize();
    for account in &mut d.ops.accounts {
        if account.name == "Parts revenue" {
            account.sales_category.clear();
        } else if account.name == "Service revenue" {
            account.sales_category = "Parts".into();
        }
    }
    let mut revised = d.invoices[0].clone();
    revised.lines[0].price = 6000;
    d.correct_invoice(id, revised, "2027-01-02", "Changed scope again").unwrap();
    let second = &d.ops.invoice_corrections[1];
    assert_eq!(second.reversed_reference, first.replacement);
    assert_eq!(d.journal[4].splits, d.journal[3].splits.iter()
        .map(|(account, amount)| (account.clone(), -*amount)).collect::<Vec<_>>());
    assert_eq!(second.before.lines[0].price, 8000);
    assert_eq!(second.after.lines[0].price, 6000);
    assert_eq!((d.invoices[0].id, &d.invoices[0].number), (id, &original.number));
    assert_eq!(d.account("Parts revenue", "0000", "9999"), 0);
    assert_eq!(d.account("Service revenue", "0000", "9999"), -6000);
    assert_eq!(d.account("HST payable", "0000", "9999"), -780);
    assert_eq!(d.journal.iter().filter(|entry| entry.reference == original.number).count(), 1);
    assert_eq!(d.journal.iter().map(|entry| &entry.reference)
        .collect::<std::collections::BTreeSet<_>>().len(), d.journal.len());
    let target = Target::Stored("ops.invoice_corrections".into(), format!("id:{}", second.id));
    assert_eq!(records::source(&d, 4), Some(target.clone()));
    assert_eq!(records::source(&d, 5), Some(target.clone()));
    let records = records::all(&d);
    let record = records.iter().find(|record| record.target == target).unwrap();
    assert_eq!(records::category(record), "History & audit");
    assert!(records::matches(&format!("{} {}", first.replacement, original.number), &record.text));

    // Customer-issued credits must follow the latest posted account, not today's mapping.
    d.ops.accounts.iter_mut().find(|a| a.name == "Service revenue").unwrap().sales_category.clear();
    d.ops.accounts.iter_mut().find(|a| a.name == "Parts revenue").unwrap().sales_category = "Parts".into();
    d.credit_invoice(id, 6000, 780, "2027-01-03", "Full credit").unwrap();
    assert_eq!(d.account("Service revenue", "0000", "9999"), 0);
    assert_eq!(d.balance(&d.invoices[0]), 0);
    balanced(&d);
}

#[test]
fn invoice_correction_preserves_legacy_journal_and_closed_period_atomicity() {
    let mut d = books();
    let id = sell(&mut d, "INV-LEGACY-CORRECTION", 10000, "2027-01-01");
    let mut revised = d.invoices[0].clone();
    revised.lines[0].price = 7500;
    d.correct_invoice(id, revised, "2027-01-02", "Legacy correction").unwrap();
    for (entry, memo) in d.journal[1..].iter_mut().zip(["Invoice correction reversal", "Corrected invoice"]) {
        entry.reference = "INV-LEGACY-CORRECTION".into();
        entry.memo = memo.into();
    }
    d.ops.invoice_corrections.clear();
    d.ops.invoice_events.last_mut().unwrap().correction = None;
    let mut d: Data = serde_json::from_value(serde_json::to_value(&d).unwrap()).unwrap();
    let legacy = serde_json::to_value(&d.journal).unwrap();
    d.settings.lock_date = "2027-01-02".into();
    let before = serde_json::to_value(&d).unwrap();
    let mut revised = d.invoices[0].clone();
    revised.lines[0].price = 9000;
    assert!(d.correct_invoice(id, revised.clone(), "2027-01-02", "Closed").is_err());
    assert_eq!(serde_json::to_value(&d).unwrap(), before);
    d.correct_invoice(id, revised, "2027-01-03", "Open period").unwrap();
    assert_eq!(serde_json::to_value(&d.journal[..3]).unwrap(), legacy);
    assert_eq!(d.ops.invoice_corrections[0].before.lines[0].price, 7500);
    assert_eq!(d.account("Accounts receivable", "0000", "9999"), 10170);
    balanced(&d);
}

#[test]
fn invoice_correction_cannot_move_paid_history_to_another_customer() {
    let mut d = books();
    let id = sell(&mut d, "INV-ZEROED-CORRECTION", 10000, "2027-01-01");
    d.pay(id, 11300, "Debit", "2027-01-02", "PAY-FULL").unwrap();
    let mut revised = d.invoices[0].clone();
    revised.lines[0].price = 0;
    d.correct_invoice(id, revised, "2027-01-03", "Scope cancelled").unwrap();
    assert_eq!(d.paid(id), 0);
    let mut customer = d.customers[0].clone();
    customer.id = 2;
    d.customers.push(customer);
    let before = serde_json::to_value(&d).unwrap();
    let mut revised = d.invoices[0].clone();
    revised.customer = 2;
    assert!(d.correct_invoice(id, revised, "2027-01-04", "Wrong customer").is_err());
    assert_eq!(serde_json::to_value(&d).unwrap(), before);
}
