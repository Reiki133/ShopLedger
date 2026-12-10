use super::*;
impl ShopApp {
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
        };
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
            |ctx| app.modal(ctx),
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
    fn invoice_can_expand_and_restore_without_losing_draft_fields() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let size = vec2(1440., 940.);
        app.new_invoice();
        app.select_invoice_customer(app.d.customers[0].id);
        app.note = "Keep this draft while resizing".into();
        app.lines[0].desc = "Brake inspection".into();
        app.lines[0].price = "120.00".into();
        for _ in 0..3 {
            frame(&mut app, &ctx, vec![], size);
        }
        let normal = ctx
            .memory(|m| m.area_rect(Id::new(("modal", false))))
            .unwrap();
        let out = frame(&mut app, &ctx, vec![], size);
        click(&mut app, &ctx, button(&out, "Full screen"), size);
        assert!(app.popup_fullscreen);
        for _ in 0..3 {
            frame(&mut app, &ctx, vec![], size);
        }
        let expanded = ctx
            .memory(|m| m.area_rect(Id::new(("modal", true))))
            .unwrap();
        assert!(
            expanded.width() > normal.width() + 200.,
            "{normal:?} -> {expanded:?}"
        );
        assert!(
            expanded.max.x <= size.x + 2. && expanded.max.y <= size.y + 2.,
            "{expanded:?}"
        );
        let out = frame(&mut app, &ctx, vec![], size);
        click(&mut app, &ctx, button(&out, "Restore window"), size);
        assert!(!app.popup_fullscreen);
        assert_eq!(app.note, "Keep this draft while resizing");
        assert_eq!(app.lines[0].price, "120.00");
        assert_eq!(app.dialog, "invoice");
    }
    #[test]
    fn all_popup_families_fit_expanded_workspaces_at_two_window_sizes() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.selected = app.d.invoices[0].id;
        app.work.target = app.d.expenses[0].id;
        app.customer = app.d.customers[0].clone();
        for size in [vec2(1080., 800.), vec2(1440., 940.)] {
            for (mode, id) in [
                ("invoice", "modal"),
                ("expense", "modal"),
                ("branding", "modal"),
                ("detail", "modal"),
                ("customer", "modal"),
                ("money", "operation_modal"),
                ("print", "operation_modal"),
                ("purchase_detail", "operation_modal"),
                ("renew_estimate", "estimate_workflow"),
                ("convert_estimate", "estimate_workflow"),
            ] {
                app.popup_fullscreen = true;
                app.dialog = mode.into();
                for _ in 0..3 {
                    frame(&mut app, &ctx, vec![], size);
                }
                let rect = ctx.memory(|m| m.area_rect(Id::new((id, true)))).unwrap();
                assert!(rect.width() >= size.x - 40., "{mode}: {rect:?}");
                assert!(
                    rect.min.x >= 0.
                        && rect.min.y >= 0.
                        && rect.max.x <= size.x + 2.
                        && rect.max.y <= size.y + 2.,
                    "{mode}: {size:?} {rect:?}"
                );
                let out = frame(&mut app, &ctx, vec![], size);
                let _ = button(&out, "Restore window");
            }
        }
    }
}
