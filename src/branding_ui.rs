use super::*;
pub(super) struct PreviewState {
    key: Vec<u8>,
    scene: Option<crate::pdf::DocumentScene>,
    logo: Option<TextureHandle>,
    error: String,
    estimate: bool,
    page: usize,
    zoom: f32,
    fit_page: bool,
    section: usize,
    narrow_preview: bool,
}
impl Default for PreviewState {
    fn default() -> Self {
        Self {
            key: vec![],
            scene: None,
            logo: None,
            error: String::new(),
            estimate: false,
            page: 0,
            zoom: 1.,
            fit_page: false,
            section: 0,
            narrow_preview: true,
        }
    }
}
impl ShopApp {
    fn live_brand_preview(&mut self, ui: &mut Ui, bottom: f32) {
        ui.label(RichText::new("Live page preview").size(18.).strong());
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(
                &mut self.brand_preview.estimate,
                false,
                RichText::new("Invoice").color(ink()),
            );
            ui.selectable_value(
                &mut self.brand_preview.estimate,
                true,
                RichText::new("Estimate").color(ink()),
            );
            ui.separator();
            if ui
                .selectable_label(
                    !self.brand_preview.fit_page && self.brand_preview.zoom == 1.,
                    "Fit width",
                )
                .clicked()
            {
                self.brand_preview.fit_page = false;
                self.brand_preview.zoom = 1.;
            }
            if ui
                .selectable_label(self.brand_preview.fit_page, "Fit page")
                .clicked()
            {
                self.brand_preview.fit_page = true;
            }
            let mut percent = (self.brand_preview.zoom * 100.).round() as u32;
            if ui
                .add(DragValue::new(&mut percent).range(50..=250).suffix("%"))
                .on_hover_text("Zoom relative to fit width")
                .changed()
            {
                self.brand_preview.zoom = percent as f32 / 100.;
                self.brand_preview.fit_page = false;
            }
        });
        let key = serde_json::to_vec(&(&self.brand, &self.d.settings, self.brand_preview.estimate))
            .unwrap_or_default();
        if self.brand_preview.key != key {
            self.brand_preview.key = key;
            match crate::branding::sample(&self.d, &self.brand, self.brand_preview.estimate)
                .and_then(|(d, i)| crate::pdf::invoice_scene(&d, &i))
            {
                Ok(scene) => {
                    self.brand_preview.logo = scene.logo.as_ref().map(|(w, h, pixels)| {
                        ui.ctx().load_texture(
                            "design-logo",
                            ColorImage::from_rgb([*w as usize, *h as usize], pixels),
                            TextureOptions::LINEAR,
                        )
                    });
                    self.brand_preview.scene = Some(scene);
                    self.brand_preview.error.clear();
                }
                Err(error) => {
                    self.brand_preview.scene = None;
                    self.brand_preview.error = error;
                }
            }
        }
        if !self.brand_preview.error.is_empty() {
            ui.colored_label(orange_color(), &self.brand_preview.error);
            return;
        }
        let Some(scene) = &self.brand_preview.scene else {
            return;
        };
        self.brand_preview.page = self
            .brand_preview
            .page
            .min(scene.pages.len().saturating_sub(1));
        if scene.pages.len() > 1 {
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(self.brand_preview.page > 0, Button::new("Previous page"))
                    .clicked()
                {
                    self.brand_preview.page -= 1;
                }
                ui.label(format!(
                    "Page {} of {}",
                    self.brand_preview.page + 1,
                    scene.pages.len()
                ));
                if ui
                    .add_enabled(
                        self.brand_preview.page + 1 < scene.pages.len(),
                        Button::new("Next page"),
                    )
                    .clicked()
                {
                    self.brand_preview.page += 1;
                }
            });
        }
        muted(ui, "Sample document · same page layout as the printed PDF");
        let viewport_height = (bottom - ui.cursor().top()).max(96.);
        let width = (ui.available_width() - 18.).max(1.);
        let scale = if self.brand_preview.fit_page {
            (width / 612.).min((viewport_height - 12.) / 792.)
        } else {
            width / 612. * self.brand_preview.zoom
        };
        let ops = &scene.pages[self.brand_preview.page];
        ScrollArea::both()
            .id_salt("live_design_page")
            .max_height(viewport_height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(((width - 612. * scale) / 2.).max(0.));
                    let (rect, _) =
                        ui.allocate_exact_size(vec2(612. * scale, 792. * scale), Sense::hover());
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 0., Color32::WHITE);
                    let color = |rgb: [f32; 3]| {
                        Color32::from_rgb(
                            (rgb[0] * 255.).round() as u8,
                            (rgb[1] * 255.).round() as u8,
                            (rgb[2] * 255.).round() as u8,
                        )
                    };
                    let point = |x: f32, y: f32| rect.min + vec2(x * scale, (792. - y) * scale);
                    for op in ops {
                        match op {
                            crate::pdf::Draw::Text {
                                text,
                                x,
                                y,
                                size,
                                color: ink,
                            } => {
                                painter.text(
                                    point(*x, *y) - vec2(0., size * scale * 0.91),
                                    Align2::LEFT_TOP,
                                    text,
                                    FontId::new(size * scale, FontFamily::Name("document".into())),
                                    color(*ink),
                                );
                            }
                            crate::pdf::Draw::Rect {
                                x,
                                y,
                                w,
                                h,
                                color: fill,
                            } => {
                                painter.rect_filled(
                                    Rect::from_min_size(
                                        point(*x, *y + *h),
                                        vec2(w * scale, h * scale),
                                    ),
                                    0.,
                                    color(*fill),
                                );
                            }
                            crate::pdf::Draw::Rule {
                                x,
                                y,
                                x2,
                                y2,
                                width,
                                color: ink,
                            } => {
                                painter.line_segment(
                                    [point(*x, *y), point(*x2, *y2)],
                                    Stroke::new((width * scale).max(0.5), color(*ink)),
                                );
                            }
                            crate::pdf::Draw::Logo { x, y, w, h } => {
                                if let Some(logo) = &self.brand_preview.logo {
                                    painter.image(
                                        logo.id(),
                                        Rect::from_min_size(
                                            point(*x, *y + *h),
                                            vec2(w * scale, h * scale),
                                        ),
                                        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                                        Color32::WHITE,
                                    );
                                }
                            }
                        }
                    }
                    painter.rect_stroke(
                        rect,
                        0.,
                        Stroke::new(1.0_f32, border_color()),
                        StrokeKind::Inside,
                    );
                });
            });
    }
    pub(super) fn branding_entry(&mut self, ui: &mut Ui) {
        card().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Invoice & estimate design")
                            .size(20.)
                            .strong(),
                    );
                    muted(
                        ui,
                        "Your logo, colors, page layout and customer-facing information.",
                    );
                    muted(
                        ui,
                        &format!(
                            "{} · {} layout · saved separately for this company",
                            self.d.settings.shop, self.d.ops.document_style.layout
                        ),
                    );
                });
                if primary(ui, "Customize printed pages").clicked() {
                    self.brand = self.d.ops.document_style.clone();
                    self.brand_logo_path.clear();
                    self.error.clear();
                    self.notice.clear();
                    self.dialog = "branding".into();
                }
            });
        });
        ui.add_space(18.);
    }
    pub(super) fn branding_editor(&mut self, ui: &mut Ui) {
        let bottom = ui.clip_rect().bottom().min(ui.ctx().screen_rect().bottom()) - 12.;
        ui.horizontal_wrapped(|ui| {
            if primary(ui, "Save design").clicked() {
                let style = self.brand.clone();
                self.commit(|d| {
                    style.validate()?;
                    d.ops.document_style = style;
                    d.log("Invoice and estimate design updated");
                    Ok(())
                });
                if self.error.is_empty() {
                    self.notice =
                        "Design saved. Newly generated documents use this appearance.".into();
                }
            }
            if ui
                .button(if self.brand_preview.estimate {
                    "Open estimate PDF"
                } else {
                    "Open invoice PDF"
                })
                .clicked()
            {
                self.preview_branding(self.brand_preview.estimate);
            }
            if ui.button("Discard & close").clicked() {
                self.brand = self.d.ops.document_style.clone();
                self.dialog.clear();
            }
            muted(ui, &self.d.settings.shop);
        });
        if !self.error.is_empty() {
            ui.colored_label(error_color(), &self.error);
        }
        if !self.notice.is_empty() {
            muted(ui, &self.notice);
        }
        if self.brand != self.d.ops.document_style {
            ui.colored_label(
                orange_color(),
                "Unsaved design changes · previewing your draft",
            );
        }
        ui.separator();
        let width = ui.available_width();
        if width < 740. {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(
                    &mut self.brand_preview.narrow_preview,
                    false,
                    "Design settings",
                );
                ui.selectable_value(&mut self.brand_preview.narrow_preview, true, "Live preview");
            });
            if self.brand_preview.narrow_preview {
                self.live_brand_preview(ui, bottom);
            } else {
                self.branding_settings(ui, bottom);
            }
        } else {
            let settings_width = (width * 0.29).clamp(280., 350.);
            let gap = 20.;
            let height = (bottom - ui.cursor().top()).max(96.);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                ui.allocate_ui_with_layout(
                    vec2(settings_width, height),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(settings_width);
                        self.branding_settings(ui, bottom);
                    },
                );
                let preview_width = width - settings_width - gap;
                ui.allocate_ui_with_layout(
                    vec2(preview_width, height),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(preview_width);
                        self.live_brand_preview(ui, bottom);
                    },
                );
            });
        }
    }
    fn branding_settings(&mut self, ui: &mut Ui, bottom: f32) {
        ui.label(RichText::new("Design settings").size(18.).strong());
        ui.horizontal_wrapped(|ui| {
            for (index, name) in ["Layout", "Branding", "Messages"].into_iter().enumerate() {
                ui.selectable_value(&mut self.brand_preview.section, index, name);
            }
        });
        ui.separator();
        ScrollArea::vertical()
            .id_salt(("design_controls", self.brand_preview.section))
            .max_height((bottom - ui.cursor().top()).max(96.))
            .auto_shrink([false, false])
            .show(ui, |ui| match self.brand_preview.section {
                0 => self.branding_layout(ui),
                1 => self.branding_identity(ui),
                _ => self.branding_messages(ui),
            });
    }

    fn branding_layout(&mut self, ui: &mut Ui) {
        ui.label(RichText::new("Choose a layout").size(18.).strong());
        ui.horizontal_wrapped(|ui| {
            for (layout, description) in [
                ("Modern", "Bold color, title band and totals panel"),
                ("Classic", "Centered letterhead and traditional rules"),
                ("Compact", "Smaller header and a denser table"),
            ] {
                if ui
                    .selectable_label(self.brand.layout == layout, layout)
                    .on_hover_text(description)
                    .clicked()
                {
                    self.brand.layout = layout.into();
                }
            }
        });
        muted(
            ui,
            match self.brand.layout.as_str() {
                "Classic" => "Centered letterhead, ruled sections and spacious rows.",
                "Compact" => "Lean header and smaller text fit more items on each page.",
                _ => "Bold title and table headers with a separate totals panel.",
            },
        );
        ui.horizontal_wrapped(|ui| {
            ui.label("Text size");
            ui.add(
                DragValue::new(&mut self.brand.text_size)
                    .range(9..=11)
                    .suffix(" pt"),
            );
            ui.label("Spacing");
            ui.add(
                DragValue::new(&mut self.brand.spacing)
                    .range(90..=140)
                    .suffix("%"),
            );
        });
        ui.separator();
        ui.label(RichText::new("Page organization").size(16.).strong());
        ui.label("Customer and vehicle order");
        ui.radio_value(
            &mut self.brand.vehicle_first,
            false,
            "Customer first, then vehicle",
        );
        ui.radio_value(
            &mut self.brand.vehicle_first,
            true,
            "Vehicle first, then customer",
        );
        ui.label("Job notes position");
        ui.radio_value(
            &mut self.brand.notes_before_items,
            true,
            "Before the item table",
        );
        ui.radio_value(
            &mut self.brand.notes_before_items,
            false,
            "After the totals",
        );
        ui.separator();
        ui.checkbox(&mut self.brand.show_contact, "Show company phone and email");
        ui.checkbox(
            &mut self.brand.show_vehicle_ids,
            "Show vehicle plate and VIN",
        );
        ui.checkbox(&mut self.brand.show_mileage, "Show odometer reading");
        ui.checkbox(&mut self.brand.show_unit_price, "Show unit prices");
        muted(
            ui,
            "Required document details and legal wording are retained.",
        );
        if ui.button("Reset design to defaults").clicked() {
            self.brand = Default::default();
            self.brand_logo_path.clear();
        }
    }

    fn branding_identity(&mut self, ui: &mut Ui) {
        field(ui, "Tagline (optional)", &mut self.brand.tagline);
        ui.horizontal_wrapped(|ui| {
            ui.label("Accent color");
            ui.color_edit_button_srgb(&mut self.brand.accent);
            for (name, color) in [
                ("Green", [35, 104, 79]),
                ("Blue", [31, 78, 121]),
                ("Charcoal", [55, 60, 67]),
                ("Burgundy", [122, 40, 66]),
            ] {
                if ui.small_button(name).clicked() {
                    self.brand.accent = color;
                }
            }
        });
        ui.add_space(8.);
        ui.label("Company logo (PNG or JPEG)");
        ui.add(
            TextEdit::singleline(&mut self.brand_logo_path)
                .hint_text("Choose or paste a logo file path")
                .desired_width(f32::INFINITY),
        );
        ui.horizontal_wrapped(|ui| {
            if ui.button("Choose logo…").clicked() {
                match runtime::file_picker(false, "Choose your company logo (PNG or JPEG)") {
                    Ok(Some(p)) => {
                        self.brand_logo_path = p.to_string_lossy().into();
                        self.import_brand_logo();
                    }
                    Ok(None) => {}
                    Err(e) => self.error = e,
                }
            }
            if ui
                .add_enabled(
                    !self.brand_logo_path.trim().is_empty(),
                    Button::new("Import path"),
                )
                .clicked()
            {
                self.import_brand_logo();
            }
            if !self.brand.logo.is_empty() && ui.button("Remove logo").clicked() {
                self.brand.logo.clear();
                self.brand.logo_name.clear();
            }
        });
        if self.brand.logo.is_empty() {
            muted(
                ui,
                "No logo selected. Your company name will lead the page.",
            );
        } else {
            muted(
                ui,
                &format!(
                    "Imported: {} · stored in this company file",
                    self.brand.logo_name
                ),
            );
            ui.horizontal(|ui| {
                ui.label("Logo position");
                ui.selectable_value(&mut self.brand.logo_left, true, "Left");
                ui.selectable_value(&mut self.brand.logo_left, false, "Right");
            });
        }
        ui.add_space(12.);
        field(ui, "Invoice heading", &mut self.brand.invoice_title);
        field(ui, "Estimate heading", &mut self.brand.estimate_title);
        muted(
            ui,
            "Draft, paid, voided and converted status labels always print separately.",
        );
    }

    fn branding_messages(&mut self, ui: &mut Ui) {
        ui.label("Payment instructions (invoices only)");
        ui.add(
            TextEdit::multiline(&mut self.brand.payment_instructions)
                .desired_rows(3)
                .desired_width(f32::INFINITY)
                .hint_text("e.g. accepted payment methods or e-transfer instructions"),
        );
        ui.label("Estimate information (estimates only)");
        ui.add(
            TextEdit::multiline(&mut self.brand.estimate_message)
                .desired_rows(3)
                .desired_width(f32::INFINITY)
                .hint_text("e.g. how to accept this estimate or book service"),
        );
        field(
            ui,
            "Page footer (optional, maximum 90 characters)",
            &mut self.brand.footer,
        );
        muted(
            ui,
            "Page numbers print automatically. The full legal footer from Business information is preserved from the posted document. Appearance changes also apply when older documents are regenerated.",
        );
    }
    fn import_brand_logo(&mut self) {
        match self
            .brand
            .import_logo(std::path::Path::new(self.brand_logo_path.trim()))
        {
            Ok(()) => {
                self.error.clear();
                self.notice = "Logo imported into the design draft. Preview it, then save.".into();
            }
            Err(e) => self.error = e,
        }
    }
    fn preview_branding(&mut self, estimate: bool) {
        let path = self.output().join(if estimate {
            "design-preview-estimate.pdf"
        } else {
            "design-preview-invoice.pdf"
        });
        match crate::branding::preview(&self.d, &self.brand, estimate, &path)
            .and_then(|_| runtime::open_document(&path))
        {
            Ok(()) => {
                self.error.clear();
                self.notice =
                    "Opened a sample PDF using your unsaved design. No transaction was created."
                        .into();
            }
            Err(e) => self.error = e,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame(app: &mut ShopApp, ctx: &Context, events: Vec<Event>) -> FullOutput {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440., 940.))),
                events,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    app.branding_editor(ui);
                });
            },
        )
    }
    #[test]
    fn preview_uses_the_workspace_and_fits_the_full_page_on_request() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        let page = |output: &FullOutput| {
            output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Rect(r)
                        if r.fill == Color32::WHITE
                            && r.rect.width() > 200.
                            && (r.rect.height() / r.rect.width() - 792. / 612.).abs() < 0.01 =>
                    {
                        Some((r.rect, s.clip_rect))
                    }
                    _ => None,
                })
                .expect("preview paper")
        };
        let _ = frame(&mut app, &ctx, vec![]);
        let (paper, clip) = page(&frame(&mut app, &ctx, vec![]));
        assert!(paper.width() > 950. && paper.right() <= clip.right());
        app.brand_preview.fit_page = true;
        let (paper, clip) = page(&frame(&mut app, &ctx, vec![]));
        assert!(
            paper.bottom() <= clip.bottom(),
            "paper {paper:?}, clip {clip:?}"
        );

        let narrow = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(520., 650.))),
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| app.branding_editor(ui));
            },
        );
        let (paper, clip) = page(&narrow);
        assert!(paper.right() <= clip.right());
    }

    #[test]
    fn saving_design_by_button_persists_only_to_active_company() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        app.brand.accent = [31, 78, 121];
        app.brand.vehicle_first = true;
        app.brand.footer = "Company A footer".into();
        frame(&mut app, &ctx, vec![]);
        let out = frame(&mut app, &ctx, vec![]);
        let pos = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.job.text == "Save design" => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .unwrap();
        frame(
            &mut app,
            &ctx,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        frame(
            &mut app,
            &ctx,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
        );
        assert!(app.error.is_empty(), "{}", app.error);
        let saved = app.store.as_ref().unwrap().load().unwrap().unwrap();
        assert_eq!(saved.ops.document_style, app.brand);
        let original_id = app.work.companies.active.clone();
        let second = app
            .work
            .companies
            .create("Company B", "Corporation", None)
            .unwrap();
        app.switch_company(&second);
        assert_eq!(app.brand, Default::default());
        app.switch_company(&original_id);
        assert_eq!(app.brand.footer, "Company A footer");
        assert_eq!(app.brand.accent, [31, 78, 121]);
    }
    #[test]
    fn selecting_layout_updates_live_page_before_saving() {
        let ctx = Context::default();
        let mut app = ShopApp::from_context(&ctx, None);
        frame(&mut app, &ctx, vec![]);
        let out = frame(&mut app, &ctx, vec![]);
        let modern = app.brand_preview.scene.as_ref().unwrap().pages.clone();
        let pos = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.job.text == "Classic" => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .unwrap();
        frame(
            &mut app,
            &ctx,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        frame(
            &mut app,
            &ctx,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
        );
        assert_eq!(app.brand.layout, "Classic");
        let classic = app.brand_preview.scene.as_ref().unwrap().pages.clone();
        assert_ne!(modern, classic);
        assert_eq!(app.d.ops.document_style.layout, "Modern");
        app.brand.layout = "Compact".into();
        frame(&mut app, &ctx, vec![]);
        assert_ne!(classic, app.brand_preview.scene.as_ref().unwrap().pages);
        assert!(app.brand_preview.error.is_empty());
        app.brand.spacing = 140;
        frame(&mut app, &ctx, vec![]);
        assert_ne!(classic, app.brand_preview.scene.as_ref().unwrap().pages);
    }
}
