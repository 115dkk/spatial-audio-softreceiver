//! The measurements, by what they answer: has it dropped out, how late is it,
//! how does it play. The counters that are for a report and not for listening
//! are folded under them.

use gpui_kit::prelude::*;
use gpui_kit::{Div, FontWeight, div};
use screen_kit::{print, px};
use screen_model::status::{MeterRow, meter_groups};

use crate::glyph::Glyph;
use crate::status::GAP;
use crate::theme;
use crate::ui::{Ui, column, sized};

impl Ui {
    pub fn measurements(&self) -> Option<Div> {
        let engine = self.engine.as_ref().filter(|_| self.is_running())?;
        let t = self.t;
        let [groups @ .., details] = meter_groups(t, &self.snapshot, engine);
        // Three columns need room for the longest label beside its value;
        // short of that each group is a block, its title beside its rows.
        let wide = !self.narrow;
        let groups = groups.into_iter().map(|group| {
            let title = self
                .value()
                .font_weight(FontWeight::SEMIBOLD)
                .child(print(group.title));
            let rows = column(0.).children(group.rows.iter().map(|it| self.meter(it)));
            if wide {
                column(8.).child(title).child(rows)
            } else {
                div()
                    .flex()
                    .items_start()
                    .gap(px(16.))
                    .child(title.flex_none().w(px(120.)).pt(px(8.)))
                    .child(rows.flex_1())
            }
        });
        let open = self.kept.details;
        let more = open.then(|| {
            div()
                .grid()
                .grid_cols(if wide { 3 } else { 1 })
                .gap_x(px(GAP))
                .gap_y(px(16.))
                .child(column(0.).children(details.rows.iter().map(|it| self.meter(it))))
                .child(
                    column(0.)
                        .when(wide, |it| it.col_span(2))
                        .child(
                            // What the numbers under it are, on the first row.
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_x(px(12.))
                                .min_h(px(40.))
                                .py(px(8.))
                                .border_t(px(1.))
                                .border_color(self.c.line)
                                .child(
                                    self.value()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(print(t.status.epoch)),
                                )
                                .child(self.hint(t.status.epoch_hint)),
                        )
                        .children(details.epochs.iter().map(|it| self.meter(it))),
                )
        });
        Some(
            self.card()
                .gap(px(16.))
                .child(self.section(t.status.meters))
                .child(
                    div()
                        .grid()
                        .grid_cols(if wide { 3 } else { 1 })
                        .gap_x(px(GAP))
                        .gap_y(px(16.))
                        .children(groups),
                )
                .child(
                    div().flex().ml(px(-13.)).child(
                        self.press("meter-details", t.status.details)
                            .quiet()
                            .small()
                            .glyph(if open { Glyph::Up } else { Glyph::Down })
                            .expanded(open)
                            .on_click(self.keeps(|kept| kept.details = !kept.details)),
                    ),
                )
                .children(more),
        )
    }

    fn meter(&self, it: &MeterRow) -> Div {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .min_h(px(40.))
            .py(px(8.))
            .border_t(px(1.))
            .border_color(self.c.line)
            .child(
                self.muted()
                    .flex_1()
                    .min_w_0()
                    .child(print(it.label.clone())),
            )
            .child(
                div()
                    .flex()
                    .items_end()
                    .flex_none()
                    .gap(px(4.))
                    .child(
                        sized(theme::SECTION)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(self.c.ink)
                            .child(print(it.value.clone())),
                    )
                    .when(!it.unit.is_empty(), |row| {
                        row.child(
                            // Two pixels taller than its size asks, so it stands
                            // on the value's baseline.
                            sized((theme::SMALL.0, 22.))
                                .text_color(self.c.ink)
                                .child(print(it.unit)),
                        )
                    }),
            )
    }
}
