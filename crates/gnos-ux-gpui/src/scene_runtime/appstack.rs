//! DECK-01C / DECK-02: the AppStack in the scene: its motion, receipt,
//! rows, icons, launches and motion trace.

use super::*;

impl SceneHost {
    /// DECK-01C: advances the AppStack's extrusion; true while it moves.
    pub(super) fn tick_stack(&mut self, motion_now: Instant) -> bool {
        #[cfg(not(feature = "component-lab"))]
        let _ = motion_now;
        #[cfg(feature = "component-lab")]
        if self.review_native_rail {
            let moving = self.stack.needs_frame();
            let reduced = self.effective_reduced_motion();
            let still = self.stack.tick(motion_now, reduced);
            if moving && !still {
                self.report_stack("settled");
            }
            return still;
        }
        false
    }

    /// DECK-01C: `GNOS_UX_APPSTACK`: the envelope, the search field, the
    /// grid and every painted tile.
    #[cfg(feature = "component-lab")]
    pub(super) fn report_stack(&self, state: &str) {
        let rect = |r: blobin_ui_core::layout::Rect| {
            format!("[{:.1},{:.1},{:.1},{:.1}]", r.x, r.y, r.width, r.height)
        };
        let current = self
            .stack
            .current()
            .map_or("None".to_owned(), |row| row.entry.as_str().to_owned());
        let Some(frame) = self.stack.frame() else {
            println!(
                "GNOS_UX_APPSTACK state={state} open={} envelope=None current={current}",
                self.stack.is_open()
            );
            return;
        };
        let tiles = frame
            .tiles
            .iter()
            .map(|t| {
                format!(
                    "{{entry={} rect={} current={} icon={} running={} pinned={} marked={}}}",
                    t.row.entry.as_str(),
                    rect(t.rect),
                    t.current,
                    t.row.icon.is_some(),
                    t.row.running,
                    t.row.pinned,
                    t.marked.len()
                )
            })
            .collect::<Vec<_>>()
            .join(";");
        // APPSTACK-UX-02: the rail (fixed ASCII slugs), the headings and
        // the chips painted.
        let rail = frame
            .rail
            .as_ref()
            .map(|rail| {
                rail.entries
                    .iter()
                    .map(|e| {
                        format!(
                            "{{{} rect={} current={} in_view={} count={} enabled={}}}",
                            e.scope.slug(),
                            rect(e.rect),
                            e.current,
                            e.in_view,
                            e.count.map_or("-".to_owned(), |n| n.to_string()),
                            e.enabled
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(";")
            })
            .unwrap_or_default();
        let rail_view = frame
            .rail
            .as_ref()
            .map_or("None".to_owned(), |r| rect(r.view));
        let rail_hidden = frame.rail_hidden.map_or("-", |h| h.slug());
        let empty_kind = frame.empty.map_or("none", |e| e.slug());
        let headings = frame
            .headings
            .iter()
            .map(|(label, r)| format!("{{{label} rect={}}}", rect(*r)))
            .collect::<Vec<_>>()
            .join(";");
        // APPSTACK-UX-02 (01C): the proposal (letters only, never what
        // was typed).
        let modes = frame
            .proposal
            .as_ref()
            .map(|p| {
                p.rows
                    .iter()
                    .map(|m| {
                        format!(
                            "{{@{} rect={} current={}}}",
                            m.mode.letter(),
                            rect(m.rect),
                            m.current
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(";")
            })
            .unwrap_or_default();
        let unknown = frame.proposal.as_ref().is_some_and(|p| p.unknown.is_some());
        let intent = self.stack.intent().slug();
        let mode = self.stack.mode().slug();
        let prefix = self.stack.prefix_len();
        println!(
            "GNOS_UX_APPSTACK state={state} open={} phase={:.3} envelope={} search={} rail_view={rail_view} rail_hidden={rail_hidden} grid={} columns={} empty={} empty_kind={empty_kind} feedback={} current={current} keys={} scope={} intent={intent} mode={mode} prefix={prefix} rail=[{rail}] modes=[{modes}] unknown={unknown} headings=[{headings}] tiles=[{tiles}]",
            self.stack.is_open(),
            frame.phase,
            rect(frame.envelope),
            rect(frame.control),
            rect(frame.grid),
            frame.columns,
            frame.empty.is_some(),
            frame.feedback.is_some(),
            frame.keys.slug(),
            self.stack.tab().slug(),
        );
    }

    /// APPSTACK-SPACE-01: `GNOS_UX_APPSTACK_CONFLICTS`, the parts of the
    /// open AppStack and of the folded Deck that overlap or leave the
    /// output, printed when they change (`none` when there are none). The
    /// scene measures its own layout; no screenshot is needed to know
    /// whether the field, the grid and the cards compete for room.
    #[cfg(feature = "component-lab")]
    pub(super) fn report_stack_conflicts(
        &mut self,
        frame: &crate::deck::stack::StackFrame,
        folded: &crate::deck::wave::DeckShape,
        output: (f32, f32),
    ) {
        // Only once the panel stands: while it extrudes its parts cross by
        // design.
        if frame.phase < 0.999 {
            return;
        }
        let mut parts = vec![("search".to_owned(), frame.control)];
        // APPSTACK-UX-02: the rail and the proposal are parts of their own;
        // while a proposal stands the rail and the grid are hidden.
        if let Some(rail) = &frame.rail {
            parts.push(("rail".to_owned(), rail.view));
        }
        if let Some(proposal) = &frame.proposal {
            parts.push(("modes".to_owned(), proposal.sheet));
        } else {
            parts.push(("grid".to_owned(), frame.grid));
        }
        parts.extend(
            folded
                .modules
                .iter()
                .filter(|(module, _)| *module != crate::deck::modules::DeckModuleId::AppStack)
                .map(|(module, rect)| (format!("module:{}", module.manifest_id()), *rect)),
        );
        parts.extend(
            folded
                .cards
                .iter()
                .enumerate()
                .map(|(i, rect)| (format!("card:{i}"), *rect)),
        );
        let (overlaps, outside) = crate::deck::stack::layout_conflicts(&parts, output);
        let rect = |r: blobin_ui_core::layout::Rect| {
            format!("[{:.1},{:.1},{:.1},{:.1}]", r.x, r.y, r.width, r.height)
        };
        let line = if overlaps.is_empty() && outside.is_empty() {
            "none".to_owned()
        } else {
            format!(
                "overlaps=[{}] outside=[{}]",
                overlaps
                    .iter()
                    .map(|(a, b, common)| format!("{{{a}+{b} {}}}", rect(*common)))
                    .collect::<Vec<_>>()
                    .join(";"),
                outside.join(";")
            )
        };
        if self.stack_conflicts_reported.as_deref() != Some(line.as_str()) {
            println!(
                "GNOS_UX_APPSTACK_CONFLICTS output={:.0}x{:.0} envelope={} {line}",
                output.0,
                output.1,
                rect(frame.envelope)
            );
            self.stack_conflicts_reported = Some(line);
        }
    }

    /// UXE-03: an icon file for a desktop-entry icon name, cached.
    #[cfg(feature = "component-lab")]
    pub(super) fn app_icon(&mut self, name: &str) -> Option<std::path::PathBuf> {
        if let Some(known) = self.app_icons.get(name) {
            return known.clone();
        }
        let search = self.app_icon_search.get_or_insert_with(|| {
            let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
            let data_home = std::env::var_os("XDG_DATA_HOME").map(std::path::PathBuf::from);
            let data_dirs = std::env::var("XDG_DATA_DIRS").ok();
            let theme = std::env::var("GNOS_UX_REFERENCE_ICON_THEME")
                .unwrap_or_else(|_| "hicolor".to_owned());
            crate::product_reference_consumer::reference_icon_search(
                home.as_deref(),
                data_home.as_deref(),
                data_dirs.as_deref(),
                &theme,
            )
        });
        let resolved = match gnosix_icon_theme::lookup(
            search,
            &gnosix_icon_theme::IconRequest {
                name,
                size: 32,
                scale: 1,
                item_theme_path: None,
            },
        ) {
            gnosix_icon_theme::IconLookup::Resolved(icon) => Some(icon.path),
            _ => None,
        };
        self.app_icons.insert(name.to_owned(), resolved.clone());
        resolved
    }

    /// DECK-01C: re-run the search for the AppStack. The tiles reuse the
    /// UXE-03 search (its `@` modes, ordering and frequency) and its typed
    /// catalog identities (D03).
    #[cfg(feature = "component-lab")]
    pub(super) fn refresh_stack_rows(&mut self, cx: &mut Context<Self>) -> bool {
        let text = self.appstack_search.read(cx).query().to_owned();
        // APPSTACK-UX-02 (01C): the field read once. `@…` being typed
        // searches nothing new (the browse rows stay); an unknown mode
        // searches nothing at all.
        let intent = crate::deck::stack_modes::FieldIntent::of(&text);
        let Some(query) = intent.search() else {
            let proposal_before = self.stack.proposal().map(|(m, c)| (m.to_vec(), c));
            let changed = self.stack.set_rows(Vec::new(), &text);
            if self.stack.proposal().map(|(m, c)| (m.to_vec(), c)) != proposal_before {
                self.report_stack("proposal");
            }
            return changed;
        };
        let query_empty = query.text.is_empty();
        #[cfg(feature = "component-lab")]
        let appstack_prefs = crate::surface_prefs::current().appstack;
        #[cfg(feature = "component-lab")]
        let search_preferences = crate::product_application_search::ApplicationSearchPreferences {
            hidden: appstack_prefs
                .hidden_apps
                .iter()
                .filter_map(|id| gnosix_application_catalog::DesktopEntryId::parse(id.clone()).ok())
                .collect(),
            ..Default::default()
        };
        #[cfg(not(feature = "component-lab"))]
        let search_preferences =
            crate::product_application_search::ApplicationSearchPreferences::default();
        #[cfg(feature = "component-lab")]
        let show_open = appstack_prefs.show_open;
        #[cfg(not(feature = "component-lab"))]
        let show_open = true;
        let content = self.product_runtime.installed_applications();
        let hits = crate::product_application_search::search_installed_applications(
            content.clone(),
            &query,
            &search_preferences,
        );
        let mut rows: Vec<crate::deck::stack::AppRow> = hits
            .into_iter()
            .map(|hit| {
                let item = content.iter().find(|c| c.reference.entry() == &hit.entry);
                let detail = item
                    .and_then(|c| c.comment.clone().or_else(|| c.generic_name.clone()))
                    .filter(|d| !d.is_empty())
                    .unwrap_or_else(|| hit.name.clone());
                let icon = item
                    .and_then(|c| c.icon.clone())
                    .and_then(|name| self.app_icon(&name));
                // DECK-02 (A04): whether it runs and whether it is pinned,
                // as the Deck shows it.
                let card = self.deck_cards.iter().find(|c| c.key == hit.entry.as_str());
                crate::deck::stack::AppRow {
                    entry: hit.entry,
                    generation: hit.generation,
                    name: hit.name,
                    detail,
                    icon,
                    favourite: hit.favourite,
                    categories: item.map(|c| c.categories.clone()).unwrap_or_default(),
                    running: show_open && card.is_some_and(|c| !c.windows.is_empty()),
                    pinned: card.is_some_and(|c| c.pinned),
                    joker: None,
                }
            })
            .collect();
        // V-008 (K3): the Jokers are searched by name only, never in a
        // category mode; they are the table's macros in table order.
        if query.mode == crate::product_application_search::ApplicationSearchMode::Name {
            let generation = self
                .product_runtime
                .application_catalog()
                .generation()
                .clone();
            let mut jokers: Vec<((u32, usize), crate::deck::stack::AppRow)> = crate::macros::list()
                .iter()
                .enumerate()
                .filter_map(|(order, def)| {
                    let name = crate::macros::display_name(def).to_owned();
                    let score = crate::macros::search_score(def, &query.text)?;
                    let slug = def.id.replace('.', "-");
                    let entry = gnosix_application_catalog::DesktopEntryId::parse(format!(
                        "joker-{slug}.desktop"
                    ))
                    .ok()?;
                    let key = crate::macros::joker_key(def.id);
                    let pinned = self.deck_cards.iter().any(|c| c.key == key);
                    Some((
                        (score, order),
                        crate::deck::stack::AppRow {
                            entry,
                            generation: generation.clone(),
                            name,
                            detail: String::new(),
                            icon: None,
                            favourite: false,
                            categories: Vec::new(),
                            running: false,
                            pinned,
                            joker: Some(def.id),
                        },
                    ))
                })
                .collect();
            // Highest score first; ties keep the table order.
            jokers.sort_by(|left, right| {
                right
                    .0
                    .0
                    .cmp(&left.0.0)
                    .then_with(|| left.0.1.cmp(&right.0.1))
            });
            rows.extend(jokers.into_iter().map(|(_, row)| row));
        }
        // APPSTACK-UX-02: the rail lists the catalogue's categories (every
        // visible application, hidden ones excluded), not only the results.
        let visible_categories: Vec<_> = rows
            .iter()
            .filter(|r| r.joker.is_none())
            .map(|r| crate::deck::stack_content::AppCategory::of(&r.categories))
            .collect();
        let ordered = crate::deck::stack::order_rows(rows, self.stack.frequency(), query_empty);
        let catalogue = self.stack.set_catalogue(visible_categories);
        let proposal_before = self.stack.proposal().map(|(m, c)| (m.to_vec(), c));
        let changed = self.stack.set_rows(ordered, &text) || catalogue;
        if self.stack.proposal().map(|(m, c)| (m.to_vec(), c)) != proposal_before {
            self.report_stack("proposal");
        }
        self.report_stack_scope();
        changed
    }

    /// APPSTACK-UX-02: `GNOS_UX_APPSTACK_SCOPE`, when the scope moved.
    #[cfg(feature = "component-lab")]
    pub(super) fn report_stack_scope(&mut self) {
        if let Some(via) = self.stack.take_scope_event() {
            let scope = self.stack.tab();
            let count = self
                .stack
                .rail_entries()
                .iter()
                .find(|e| e.scope == scope)
                .and_then(|e| e.count)
                .map_or("-".to_owned(), |n| n.to_string());
            println!(
                "GNOS_UX_APPSTACK_SCOPE scope={} via={} keys={} count={count}",
                scope.slug(),
                via.slug(),
                self.stack.keys().slug()
            );
        }
    }

    /// DECK-01C: apply an AppStack outcome. Returns whether the event was
    /// the AppStack's.
    #[cfg(feature = "component-lab")]
    pub(super) fn apply_stack_outcome(
        &mut self,
        outcome: crate::deck::stack::StackOutcome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let crate::deck::stack::StackOutcome {
            consumed,
            changed,
            opened,
            closed,
            launch,
            macro_run,
            drag,
            edit,
            refused,
            keys_moved,
            quiet,
        } = outcome;
        // APPSTACK-UX-02 (01C): a mode chosen in the proposal, or the `@…`
        // token dropped, rewrites the field; a refusal writes nothing.
        if let Some((field_edit, via)) = edit {
            let query = self.appstack_search.read(cx).query().to_owned();
            let next = crate::deck::stack_modes::apply(&query, field_edit);
            self.appstack_search
                .update(cx, |search, cx| search.set_query(next, cx));
            self.refresh_stack_rows(cx);
            let (op, mode) = match field_edit {
                crate::deck::stack_modes::FieldEdit::Mode(mode) => ("choose", mode.slug()),
                crate::deck::stack_modes::FieldEdit::DropToken => ("drop", "-"),
            };
            println!(
                "GNOS_UX_APPSTACK_MODE op={op} mode={mode} via={} reason=-",
                via.slug()
            );
            self.report_stack("mode");
            let handle = gpui::Focusable::focus_handle(self.appstack_search.read(cx), cx);
            window.focus(&handle, cx);
        }
        if let Some(refusal) = refused {
            println!(
                "GNOS_UX_APPSTACK_MODE op=refused mode=- via=enter reason={}",
                refusal.slug()
            );
        }
        if opened {
            self.refresh_product_runtime();
            self.appstack_search
                .update(cx, |search, cx| search.clear(cx));
            self.refresh_stack_rows(cx);
            let handle = gpui::Focusable::focus_handle(self.appstack_search.read(cx), cx);
            window.focus(&handle, cx);
            self.report_stack("opened");
        }
        if closed {
            self.appstack_search
                .update(cx, |search, cx| search.clear(cx));
            self.report_stack("closed");
        }
        // DECK-01D: a tile pulled out of the grid is carried to the Deck.
        if let Some(row) = drag {
            self.deck_tile_drag(row, cx);
        }
        // APPSTACK-UX-02: the scope's receipt, the keyboard's move, and a
        // hover-only change repainted without a receipt.
        self.report_stack_scope();
        if keys_moved {
            self.report_stack("keys");
        }
        if let Some((entry, generation)) = launch {
            self.launch_from_stack(entry, generation, window, cx);
        } else if let Some(macro_id) = macro_run {
            // V-008: a Joker tile plays its macro and the AppStack closes
            // like after a launch (mockup `launchFromStack`, K4).
            self.run_macro(macro_id, None, window, cx);
            #[cfg(feature = "component-lab")]
            let close_on_launch = crate::surface_prefs::current().appstack.close_on_launch;
            #[cfg(not(feature = "component-lab"))]
            let close_on_launch = true;
            if close_on_launch {
                let outcome = self.stack.close();
                self.apply_stack_outcome(outcome, window, cx);
            } else {
                self.start_motion_driver(cx);
                cx.notify();
            }
        } else if changed && !opened && !closed && !keys_moved && !quiet {
            self.report_stack("changed");
        }
        // SETTINGS-DECK-01: the panel went back in by itself (Escape, a
        // press outside) while it showed Settings: Settings goes in too.
        if !self.stack.is_open() && self.settings.is_open() && self.settings.is_hosted() {
            self.attention_close(&[crate::attention::Attendant::Settings], cx);
        }
        if changed || opened || closed {
            self.start_motion_driver(cx);
            cx.notify();
        }
        consumed
    }

    /// DECK-01C: launch the tile the user saw, through the typed capability.
    /// The tile's catalog generation must still be current; otherwise the
    /// launch is refused rather than retargeted (the AppStack identity rule).
    #[cfg(feature = "component-lab")]
    pub(super) fn launch_from_stack(
        &mut self,
        entry: gnosix_application_catalog::DesktopEntryId,
        generation: gnosix_application_catalog::CatalogGeneration,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.refresh_product_runtime();
        let selected = self
            .product_runtime
            .installed_applications()
            .into_iter()
            .find(|c| c.reference.entry() == &entry && c.reference.generation() == &generation);
        let Some(selected) = selected else {
            println!(
                "GNOS_UX_APPSTACK_LAUNCH entry={} outcome=STALE detail=catalog_changed",
                entry.as_str()
            );
            self.stack
                .set_feedback(Some("The application list changed; try again".to_owned()));
            self.refresh_stack_rows(cx);
            self.report_stack("feedback");
            return;
        };
        let record =
            crate::product_launch::launch_application(&mut self.product_runtime, &selected);
        // CURSOR-01B: the pointer says it is starting until its window is
        // there.
        #[cfg(feature = "component-lab")]
        self.note_launch(&record, cx);
        let launched = record.terminal.as_ref().is_some_and(|t| t.is_launched());
        println!(
            "GNOS_UX_APPSTACK_LAUNCH entry={} outcome={} detail={}",
            record.entry.as_str(),
            record.terminal.as_ref().map_or("NONE", |t| t.code()),
            record.detail
        );
        if launched {
            self.stack.record_launch(&entry);
            #[cfg(feature = "component-lab")]
            let close_on_launch = crate::surface_prefs::current().appstack.close_on_launch;
            #[cfg(not(feature = "component-lab"))]
            let close_on_launch = true;
            if close_on_launch {
                let outcome = self.stack.close();
                self.apply_stack_outcome(outcome, window, cx);
            } else {
                // Q4 (M6): the AppStack stays open; the opened mark follows.
                println!("GNOS_UX_APPSTACK_LAUNCH kept_open=1");
                if self.refresh_stack_rows(cx) {
                    self.report_stack("feedback");
                }
                self.start_motion_driver(cx);
                cx.notify();
            }
        } else {
            self.stack
                .set_feedback(Some(format!("Could not start {}", selected.name)));
            self.report_stack("feedback");
        }
    }

    pub(super) fn begin_appstack_motion_trace(&mut self, target_open: bool) {
        if self.appstack_motion_trace {
            self.appstack_motion_trace_target = Some(target_open);
            self.appstack_motion_trace_frame = 0;
            self.appstack_motion_trace_started = Some(Instant::now());
            self.appstack_motion_trace_previous = None;
        }
    }

    pub(super) fn record_appstack_motion_frame(
        &mut self,
        frame: &crate::product_shared_envelope::SharedDockEnvelope,
    ) {
        if !self.appstack_motion_trace {
            return;
        }
        let open = frame.motion.target_open;
        if self.appstack_motion_trace_target != Some(open) {
            self.begin_appstack_motion_trace(open);
        }
        if self.appstack_motion_trace_frame >= 512 {
            return;
        }
        let now = Instant::now();
        let dt = self
            .appstack_motion_trace_previous
            .replace(now)
            .map_or(0.0, |p| now.duration_since(p).as_secs_f64() * 1000.0);
        let elapsed = self
            .appstack_motion_trace_started
            .map_or(0.0, |p| now.duration_since(p).as_secs_f64() * 1000.0);
        self.appstack_motion_trace_frame += 1;
        let rect =
            |r: gnos_ux_surface::grammar::GeometryRect| [r.left(), r.top(), r.right(), r.bottom()];
        println!(
            "GNOS_UX_APPSTACK_MOTION_TRACE {{\"schema\":\"gnosix.shared-envelope.debug.v1\",\"surface\":\"AppStackInner\",\"parent\":\"SharedDockEnvelope\",\"material_owner\":\"SharedDockEnvelope\",\"inner_roles\":[\"DockControls\",\"ApplicationList\"],\"frame\":{},\"elapsed_ms\":{elapsed:.3},\"delta_ms\":{dt:.3},\"driver_active\":{},\"needs_next_frame\":{},\"target_open\":{open},\"horizontal\":{:.6},\"vertical\":{:.6},\"reveal\":{:.6},\"velocity\":[{:.6},{:.6},{:.6}],\"outer_bounds\":{:?},\"structural_dock\":{:?},\"painted_dock_request\":{:?},\"DockInner\":{:?},\"AppStackInner\":{:?},\"content_clip\":{:?},\"interactable\":{},\"baseline\":{},\"input_regions\":{:?}}}",
            self.appstack_motion_trace_frame,
            self.motion_driver.active,
            !frame.motion.is_settled_for(open),
            frame.motion.horizontal.value,
            frame.motion.vertical.value,
            frame.motion.reveal.value,
            frame.motion.horizontal.velocity,
            frame.motion.vertical.velocity,
            frame.motion.reveal.velocity,
            rect(frame.geometry.outer),
            rect(frame.geometry.structural),
            rect(frame.geometry.painted_request),
            rect(frame.dock.bounds),
            rect(frame.appstack.bounds),
            rect(frame.content_clip),
            frame.appstack.interactable,
            frame.geometry.outer.bottom(),
            frame
                .input_regions()
                .into_iter()
                .map(rect)
                .collect::<Vec<_>>()
        );
    }

    /// Toggle the AppStack surface.
    ///
    /// Opening the AppStack closes the workspace summary and vice versa, which
    /// is what `ProductPanelState::toggled` encodes. The transition is a
    /// replacement rather than a second flag so the two surfaces can never both
    /// be open.
    ///
    /// Gated with the Dock control that owns it: the affordance is a production
    /// Dock item, alongside the workspace controls, and a build without that
    /// Dock has no affordance to activate.
    #[cfg(feature = "r13-production-client")]
    pub(super) fn toggle_appstack_panel(&mut self, cx: &mut Context<Self>) {
        self.refresh_product_runtime();
        if !self.product_runtime.semantic().can_open_appstack() {
            return;
        }
        self.product_panel = self.product_panel.toggled(ProductPanelState::AppStack);
        self.begin_appstack_motion_trace(self.product_panel.is_appstack());
        println!(
            "GNOS_UX_PRODUCT_APPSTACK panel={}",
            self.product_panel.as_str()
        );
        if let Some(perf) = &self.perf_counters {
            perf.interaction_notifies.fetch_add(1, Ordering::Relaxed);
        }
        // The workspace summary animates out of the bar, so closing one surface
        // to open another is a motion the solver still has to resolve.
        self.start_motion_driver(cx);
        cx.notify();
    }
}
