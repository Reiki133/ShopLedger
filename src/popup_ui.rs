use super::*;
impl ShopApp {
    pub(super) fn is_record_workspace(&self) -> bool {
        matches!(
            self.dialog.as_str(),
            "invoice"
                | "detail"
                | "customer"
                | "vendor"
                | "expense"
                | "history"
                | "item"
                | "journal"
                | "branding"
        )
    }
    fn close_record_workspace(&mut self) {
        if self.work.return_to == "invoice" {
            self.dialog = "invoice".into();
            self.work.return_to.clear();
        } else {
            self.dialog.clear();
        }
        self.pending_workspace_close = false;
        self.pending_workspace_close_dialog.clear();
        self.error.clear();
    }
    pub(super) fn record_workspace(&mut self, ctx: &Context) {
        if !self.is_record_workspace()
            || matches!(
                self.dialog.as_str(),
                "invoice" | "detail" | "customer" | "vendor" | "expense"
                    | "history" | "item" | "journal" | "branding"
            )
        {
            return;
        }
        let mode = self.dialog.clone();
        let title = match mode.as_str() {
            "invoice" if self.work.action == "correct_invoice" => "Correct invoice",
            "invoice" if self.estimate => "Estimate",
            "invoice" => "Invoice",
            "detail" => "Document",
            "customer" => "Customer",
            "vendor" => "Supplier",
            "expense" => "Purchase",
            "history" => "Service history",
            "item" => "Catalog item",
            "journal" => "Manual journal entry",
            "branding" => "Document design",
            _ => "Details",
        };
        let editing = matches!(
            mode.as_str(),
            "invoice" | "customer" | "vendor" | "expense" | "item" | "journal" | "branding"
        );
        let screen_width = ctx.screen_rect().width();
        let (default_width, min_width, max_width) = if mode == "branding" {
            (
                (screen_width * 0.54).clamp(780., 1080.),
                (screen_width - 300.).clamp(700., 860.),
                1120.,
            )
        } else if mode == "invoice" {
            ((screen_width * 0.40).clamp(620., 800.), 560., 920.)
        } else {
            ((screen_width * 0.38).clamp(560., 760.), 460., 900.)
        };
        SidePanel::right(Id::new(("record_workspace", mode.as_str())))
            .default_width(default_width)
            .min_width(min_width)
            .max_width(max_width)
            .resizable(true)
            .frame(
                Frame::new()
                    .fill(card_color())
                    .stroke(Stroke::new(1.0_f32, border_color()))
                    .inner_margin(Margin::symmetric(20, 14)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(title).size(20.).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Close  ×").clicked() {
                            if editing {
                                self.pending_workspace_close = true;
                                self.pending_workspace_close_dialog = mode.clone();
                            } else {
                                self.close_record_workspace();
                            }
                        }
                    });
                });
                if self.pending_workspace_close {
                    Frame::new()
                        .fill(warning_fill_color())
                        .corner_radius(6.)
                        .inner_margin(10)
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new("Discard unsaved changes?")
                                        .strong()
                                        .color(orange_color()),
                                );
                                if ui.button("Keep editing").clicked() {
                                    self.pending_workspace_close = false;
                                    self.pending_workspace_close_dialog.clear();
                                }
                                if ui.button("Discard changes").clicked() {
                                    self.close_record_workspace();
                                }
                            });
                        });
                }
                ui.separator();
                ScrollArea::vertical()
                    .id_salt((
                        "record_workspace_scroll",
                        self.active_tab_id(),
                        mode.clone(),
                    ))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        match mode.as_str() {
                            "branding" => self.branding_editor(ui),
                            "invoice" => self.invoice_editor(ui),
                            "detail" => self.detail(ui),
                            "customer" => self.customer_editor(ui),
                            "vendor" => self.vendor_form(ui),
                            "expense" => self.purchase_editor(ui),
                            "history" => self.history(ui),
                            "item" => self.item_editor(ui),
                            "journal" => self.journal_editor(ui),
                            _ => {}
                        }
                        if !self.error.is_empty() {
                            ui.add_space(10.);
                            ui.colored_label(orange_color(), &self.error);
                        }
                    });
            });
    }
    pub(super) fn popup_window<'a>(&self, ctx: &Context, title: &'a str, id: &str) -> Window<'a> {
        let window = Window::new(title)
            .id(Id::new((id, self.popup_fullscreen)))
            .collapsible(false);
        if self.popup_fullscreen {
            let screen = ctx.screen_rect();
            // Window size is its content size, so leave room for its frame/title bar.
            window
                .fixed_pos(screen.min + vec2(4., 4.))
                .fixed_size((screen.size() - vec2(24., 52.)).max(vec2(200., 150.)))
                .movable(false)
                .resizable(false)
        } else {
            window
                .resizable(true)
                .anchor(Align2::CENTER_CENTER, [0., 0.])
                .max_size((ctx.screen_rect().size() - vec2(64., 80.)).max(vec2(200., 150.)))
        }
    }
    pub(super) fn popup_controls(&mut self, ui: &mut Ui) {
        if self.popup_fullscreen {
            ui.set_min_width((ui.ctx().screen_rect().width() - 32.).max(200.));
        }
        ui.horizontal(|ui| {
            if ui
                .button(if self.popup_fullscreen {
                    "Restore window"
                } else {
                    "Full screen"
                })
                .on_hover_text("Expand or restore this popup · F11")
                .clicked()
            {
                self.popup_fullscreen = !self.popup_fullscreen;
                ui.ctx().request_repaint();
            }
            muted(
                ui,
                if self.popup_fullscreen {
                    "Expanded workspace · your entries stay in place"
                } else {
                    "Expand for more room to work"
                },
            );
        });
        ui.separator();
    }
    pub(super) fn popup_width(&self, ui: &mut Ui, normal: f32) {
        let width = if self.popup_fullscreen && !self.dialog.is_empty() {
            (ui.ctx().screen_rect().width() - 48.).max(200.)
        } else {
            normal.min((ui.ctx().screen_rect().width() - 80.).max(200.))
        }
        .min(ui.available_width());
        ui.set_width(width);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame(app: &mut ShopApp, ctx: &Context, events: Vec<Event>, size: Vec2) -> FullOutput {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            },
            |ctx| {
                if app.full_page_dialog_active() {
                    CentralPanel::default().show(ctx, |ui| app.full_page_dialog(ui));
                } else {
                    app.record_workspace(ctx);
                    CentralPanel::default().show(ctx, |_| {});
                    app.modal(ctx);
                }
            },
        )
    }
    fn button(out: &FullOutput, label: &str) -> Pos2 {
        out.shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.job.text == label => Some(t.pos + t.galley.size() * 0.5),
                _ => None,
            })
            .unwrap_or_else(|| panic!("Button missing: {label}"))
    }
    fn click(app: &mut ShopApp, ctx: &Context, pos: Pos2, size: Vec2) {
        frame(
            app,
            ctx,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            size,
        );
        frame(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
            size,
        );
    }
    #[test]
    fn invoice_workspace_guards_unsaved_draft_fields_when_closing() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let size = vec2(1440., 940.);
        app.new_invoice();
        app.select_invoice_customer(app.d.customers[0].id);
        app.note = "Keep this draft while resizing".into();
        app.lines[0].desc = "Brake inspection".into();
        app.lines[0].price = "120.00".into();
        let out = frame(&mut app, &ctx, vec![], size);
        click(&mut app, &ctx, button(&out, "Close  ×"), size);
        assert!(app.pending_workspace_close);
        assert_eq!(app.dialog, "invoice");
        let out = frame(&mut app, &ctx, vec![], size);
        click(&mut app, &ctx, button(&out, "Keep editing"), size);
        assert!(!app.pending_workspace_close);
        assert_eq!(app.note, "Keep this draft while resizing");
        assert_eq!(app.lines[0].price, "120.00");
        assert_eq!(app.dialog, "invoice");
    }
    #[test]
    fn close_confirmation_does_not_follow_a_different_dialog() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.dialog = "invoice".into();
        app.pending_workspace_close = true;
        app.pending_workspace_close_dialog = "invoice".into();
        app.dialog = "customer".into();

        frame(&mut app, &ctx, vec![], vec2(1440., 940.));

        assert!(!app.pending_workspace_close);
    }
    #[test]
    fn labor_employee_picker_uses_the_company_roster() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let size = vec2(1440., 940.);
        app.new_invoice();
        app.lines[0].category = "Labour".into();
        app.d.ops.employees = vec!["Jamie".into(), "Riley".into()];

        let out = frame(&mut app, &ctx, vec![], size);
        click(
            &mut app,
            &ctx,
            button(&out, "Internal hours & employee (optional)"),
            size,
        );
        let out = frame(&mut app, &ctx, vec![], size);
        click(&mut app, &ctx, button(&out, "Unassigned"), size);
        let out = frame(&mut app, &ctx, vec![], size);
        click(&mut app, &ctx, button(&out, "Riley"), size);

        assert_eq!(app.lines[0].employee, "Riley");
    }
    #[test]
    fn record_workspaces_and_focused_modals_render_at_two_window_sizes() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.selected = app.d.invoices[0].id;
        app.work.target = app.d.expenses[0].id;
        app.customer = app.d.customers[0].clone();
        for size in [vec2(1080., 800.), vec2(1440., 940.)] {
            for mode in [
                "invoice", "expense", "branding", "detail", "customer", "vendor",
            ] {
                app.dialog = mode.into();
                let out = frame(&mut app, &ctx, vec![], size);
                let _ = button(&out, "Close  ×");
            }
            for mode in [
                "money",
                "print",
                "purchase_detail",
                "renew_estimate",
                "convert_estimate",
                "companies",
                "email",
                "statement",
                "recurring",
                "asset",
                "transfer",
                "bank_match",
                "interest_edit",
                "tax_adjust",
            ] {
                app.dialog = mode.into();
                frame(&mut app, &ctx, vec![], size);
            }
            app.dialog.clear();
            app.navigate_page(12);
            frame(&mut app, &ctx, vec![], size);
        }
    }
}
