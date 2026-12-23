//! The LED bar graph (법칙 9): one part, a black housing seated in the
//! plate and a column of tinted lenses that keep a trace of their colour
//! when dark. The lenses are the page's; the light in them moves over it at
//! the meters' pace.

use gpui_kit::prelude::*;
use gpui_kit::{
    Bounds, Corners, Div, Pixels, Window, canvas, div, fill, linear_color_stop, linear_gradient,
    point, px, size,
};
use screen_kit::moving;
use screen_model::map::strength;
use screen_model::power::loudest;

use crate::frame::Overhang;
use crate::materials::{drop_shadow, inset_shadow, spread};
use crate::scope::Scope;
use crate::theme::{BLACK, RESIN, Tint, Tone, WHITE, hex};

/// From one lens to the next, and the gap between them.
const PITCH: f32 = 8.;
const GAP: f32 = 2.;

/// Where a column's lenses stand in its housing: as many whole ones as it
/// holds, so none is taller than its neighbour, and what is left over evenly
/// at both ends.
struct Column {
    count: usize,
    foot: Pixels,
    pitch: Pixels,
    gap: Pixels,
    bounds: Bounds<Pixels>,
}

impl Column {
    fn of(bounds: Bounds<Pixels>, pitch: Pixels, gap: Pixels, window: &Window) -> Self {
        let (pitch, gap) = (window.pixel_snap(pitch), window.pixel_snap(gap));
        let count = ((bounds.size.height + gap) / pitch).floor().max(1.) as usize;
        let spare = bounds.size.height + gap - pitch * count as f32;
        Self {
            count,
            foot: bounds.bottom() - window.pixel_snap(spare * 0.5),
            pitch,
            gap,
            bounds,
        }
    }

    /// The lens `index` from the foot.
    fn place(&self, index: usize) -> Bounds<Pixels> {
        let top = self.foot - self.pitch * (index + 1) as f32 + self.gap;
        let lens = size(self.bounds.size.width, self.pitch - self.gap);
        Bounds::new(point(self.bounds.left(), top), lens)
    }

    fn paint(&self, index: usize, (top, foot): (Tint, Tint), window: &mut Window) {
        let fall = linear_gradient(
            180.,
            linear_color_stop(top, 0.),
            linear_color_stop(foot, 1.),
        );
        window.paint_quad(fill(self.place(index), fall).corner_radii(ROUND));
    }
}

const ROUND: Corners<Pixels> = Corners {
    top_left: px(1.5),
    top_right: px(1.5),
    bottom_right: px(1.5),
    bottom_left: px(1.5),
};

/// The bar graph of the input `lane`, lit from its foot by the loudest sound
/// in it; dark while it is not `live`.
pub(crate) fn ladder(scope: &Scope, lane: u16, live: bool) -> Div {
    let palette = scope.palette;
    let tint = Tone::Lane(lane).tint();
    let (pitch, gap) = (scope.px(PITCH), scope.px(GAP));
    let dark = (
        tint.mix(0.3, hex(0x2a_2b2d)),
        tint.mix(0.17, hex(0x16_1718)),
    );
    let lit = (tint.mix(0.55, WHITE), tint);
    let glow = scope.px(6.);
    let lenses = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let column = Column::of(bounds, pitch, gap, window);
            for index in 0..column.count {
                column.paint(index, dark, window);
            }
        },
    );
    let rails = Overhang::of(scope);
    let light = moving(scope, move |engine, bounds, window, _| {
        let level = engine.map_or(0., |engine| strength(loudest(engine, lane)));
        let column = Column::of(bounds, pitch, gap, window);
        let on = (level.clamp(0., 1.) * column.count as f64).round() as usize;
        if on == 0 {
            return;
        }
        let whole =
            Bounds::from_corners(column.place(on - 1).origin, column.place(0).bottom_right());
        let halo = gpui_kit::BoxShadow {
            color: tint.alpha(0.5).into(),
            offset: point(px(0.), px(0.)),
            blur_radius: glow,
            spread_radius: px(0.),
            inset: false,
        };
        rails.under(window, |window| {
            window.paint_drop_shadows(whole, ROUND, &[halo]);
            for index in 0..on {
                column.paint(index, lit, window);
                rails.cast(column.place(index), ROUND, window);
            }
        });
    });
    div()
        .flex_none()
        .w(scope.px(21.))
        .p(scope.px(3.))
        .rounded(scope.px(4.))
        .bg(linear_gradient(
            90.,
            linear_color_stop(RESIN[1], 0.),
            linear_color_stop(RESIN[2], 1.),
        ))
        .shadow(vec![
            drop_shadow(1., 2., 3., palette.cast),
            spread(drop_shadow(0., 0., 0., BLACK.alpha(0.5)), 1.),
            inset_shadow(1., 1., 0., WHITE.alpha(0.09)),
        ])
        .child(
            div()
                .relative()
                .size_full()
                .child(lenses.absolute().size_full())
                .children(live.then_some(light)),
        )
}
