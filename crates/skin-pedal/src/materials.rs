//! The metal, and the tools the drawn parts are made with (법칙 7).
//!
//! What GPUI does not paint itself (radial light, blur, grain, a lathe's
//! fan of reflections) is an SVG rasterized once by [`art`]. The light comes
//! from the top left in all of them.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, BoxShadow, Corners, DevicePixels, Div, Element, ElementId, Global,
    GlobalElementId, InspectorElementId, LayoutId, Pixels, RenderImage, SharedString, Style,
    SvgSize, Window, div, linear_color_stop, linear_gradient, point, quad, relative, size,
};
use screen_kit::{art, px};

use crate::scope::Scope;
use crate::theme::{BLACK, Palette, Tint, WHITE};

/// The degree, clockwise from twelve o'clock, the light comes from.
pub(crate) const LIGHT: f32 = 315.;

thread_local! {
    /// The drawings made so far, by name and variation, so a frame does not
    /// write the same SVG again.
    static DRAWINGS: RefCell<HashMap<u64, SharedString>> = RefCell::default();
}

/// The drawing `name` in one `variation`, written the first time it is asked
/// for.
pub(crate) fn drawing(
    name: &'static str,
    variation: impl Hash,
    write: impl FnOnce() -> String,
) -> SharedString {
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    variation.hash(&mut hasher);
    let key = hasher.finish();
    if let Some(svg) = DRAWINGS.with_borrow(|all| all.get(&key).cloned()) {
        return svg;
    }
    let svg = SharedString::from(write());
    DRAWINGS.with_borrow_mut(|all| all.insert(key, svg.clone()));
    svg
}

/// An SVG whose origin is the middle of a drawing `width` by `height`.
pub(crate) fn centred(width: f32, height: f32, body: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {width} {height}">{body}</svg>"##,
        -width / 2.,
        -height / 2.
    )
}

/// An SVG whose origin is the top left of a part, with `bleed` round it for
/// its shadow and light.
pub(crate) fn cornered(width: f32, height: f32, bleed: f32, body: &str) -> String {
    let (w, h) = (width + 2. * bleed, height + 2. * bleed);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {w} {h}">{body}</svg>"##,
        -bleed, -bleed
    )
}

/// `<stop>`s from offsets and colours.
pub(crate) fn stops(list: &[(f32, Tint)]) -> String {
    list.iter().fold(String::new(), |mut all, (offset, tint)| {
        let _ = write!(
            all,
            r##"<stop offset="{offset}" stop-color="{tint}" stop-opacity="{}"/>"##,
            tint.a
        );
        all
    })
}

/// A radial gradient in the drawing's own units.
pub(crate) fn radial(id: &str, cx: f32, cy: f32, r: f32, list: &[(f32, Tint)]) -> String {
    format!(
        r##"<radialGradient id="{id}" gradientUnits="userSpaceOnUse" cx="{cx}" cy="{cy}" r="{r}">{}</radialGradient>"##,
        stops(list)
    )
}

/// A linear gradient in the drawing's own units.
pub(crate) fn linear(id: &str, from: (f32, f32), to: (f32, f32), list: &[(f32, Tint)]) -> String {
    format!(
        r##"<linearGradient id="{id}" gradientUnits="userSpaceOnUse" x1="{}" y1="{}" x2="{}" y2="{}">{}</linearGradient>"##,
        from.0,
        from.1,
        to.0,
        to.1,
        stops(list)
    )
}

/// A Gaussian blur with room for its tail.
pub(crate) fn blur(id: &str, deviation: f32) -> String {
    format!(
        r##"<filter id="{id}" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="{deviation}"/></filter>"##
    )
}

/// How bright turned metal is at `angle`: the lathe's rings throw the light
/// back in a bow tie through the light's direction, with a weaker one from
/// the room beside it.
pub(crate) fn turned(angle: f32) -> f32 {
    let lobe = |centre: f32, width: f32| {
        let away = (angle - centre).rem_euclid(180.);
        let away = away.min(180. - away);
        (-(away / width).powi(2)).exp()
    };
    let towards = (angle - LIGHT).to_radians().cos();
    0.44 + 0.46 * lobe(LIGHT, 24.) + 0.26 * lobe(LIGHT + 68., 17.) + 0.07 * towards
}

/// A disc or ring from `inner` to `outer` in narrow wedges, each shaded by
/// its angle: SVG has no conic gradient. Give it a slight blur and a clip.
pub(crate) fn fan(inner: f32, outer: f32, wedges: usize, shade: impl Fn(f32) -> Tint) -> String {
    let step = 360. / wedges as f32;
    let at = |radius: f32, angle: f32| {
        let (sin, cos) = angle.to_radians().sin_cos();
        (radius * sin, -radius * cos)
    };
    (0..wedges).fold(String::new(), |mut all, wedge| {
        let from = step * wedge as f32;
        // Overlapping a little, so no seam shows between two of them.
        let to = from + step * 1.3;
        let tint = shade(from + step / 2.);
        let ((ax, ay), (bx, by)) = (at(outer, from), at(outer, to));
        let ((cx, cy), (dx, dy)) = (at(inner, to), at(inner, from));
        let _ = write!(
            all,
            r##"<path fill="{tint}" d="M{ax:.2} {ay:.2}L{bx:.2} {by:.2}L{cx:.2} {cy:.2}L{dx:.2} {dy:.2}Z"/>"##
        );
        all
    })
}

/// The points of a hexagon with a corner to the right of its top.
pub(crate) fn hexagon(radius: f32) -> String {
    (0..6)
        .map(|corner| {
            let (sin, cos) = (std::f32::consts::FRAC_PI_3 * corner as f32
                + std::f32::consts::FRAC_PI_6)
                .sin_cos();
            format!("{:.2},{:.2}", radius * cos, radius * sin)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A drawn part `width` by `height` in the layout whose raster reaches
/// `bleed` past it on every side.
pub(crate) fn cast(
    scope: &Scope,
    svg: SharedString,
    (width, height): (f32, f32),
    bleed: f32,
) -> Div {
    let (w, h, b) = (scope.px(width), scope.px(height), scope.px(bleed));
    div()
        .relative()
        .flex_none()
        .w(w)
        .h(h)
        .child(
            div()
                .absolute()
                .left(-b)
                .top(-b)
                .child(art(svg, w + b * 2., h + b * 2.)),
        )
}

// ---------------------------------------------------------------- the box's metal

/// The blasted aluminium's speckle: each grain a bright or a dark fleck, so
/// the plate stays as light as it is.
const BLASTED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 240"><filter id="l" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency="1.05" numOctaves="2" seed="3" stitchTiles="stitch"/><feColorMatrix values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  1.5 0 0 0 -.77"/></filter><filter id="d" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency="1.05" numOctaves="2" seed="3" stitchTiles="stitch"/><feColorMatrix values="0 0 0 0 .1  0 0 0 0 .1  0 0 0 0 .11  -.75 0 0 0 .35"/></filter><rect width="240" height="240" filter="url(#l)" opacity=".46"/><rect width="240" height="240" filter="url(#d)" opacity=".28"/></svg>"##;

/// The dark metal's brushing: long hairlines, bright and dark, all one way.
/// The tile's left end fades from what follows its right one, so a hairline
/// runs on from tile to tile; the noise's own stitching leaves a seam.
const BRUSHED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 1600 256"><defs><filter id="l" filterUnits="userSpaceOnUse" x="0" y="0" width="2000" height="256"><feTurbulence type="fractalNoise" baseFrequency=".0016 .72" numOctaves="3" seed="7"/><feColorMatrix values="0 0 0 0 .92  0 0 0 0 .95  0 0 0 0 1  1.7 0 0 0 -.87"/></filter><filter id="d" filterUnits="userSpaceOnUse" x="0" y="0" width="2000" height="256"><feTurbulence type="fractalNoise" baseFrequency=".0016 .72" numOctaves="3" seed="7"/><feColorMatrix values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  -1.7 0 0 0 .83"/></filter><linearGradient id="in" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="400" y2="0"><stop offset="0" stop-color="#000"/><stop offset="1" stop-color="#fff"/></linearGradient><linearGradient id="out" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="400" y2="0"><stop offset="0" stop-color="#fff"/><stop offset="1" stop-color="#000"/></linearGradient><mask id="rest" maskUnits="userSpaceOnUse" x="0" y="0" width="1600" height="256"><rect width="1600" height="256" fill="url(#in)"/></mask><mask id="lead" maskUnits="userSpaceOnUse" x="0" y="0" width="1600" height="256"><rect width="1600" height="256" fill="url(#out)"/></mask><g id="hair"><rect width="2000" height="256" filter="url(#l)" opacity=".125"/><rect width="2000" height="256" filter="url(#d)" opacity=".36"/></g></defs><g mask="url(#rest)"><use xlink:href="#hair"/></g><g mask="url(#lead)"><use xlink:href="#hair" x="-1600"/></g></svg>"##;

/// The light on the whole plate, soft enough to be stretched to any size.
fn sheen(palette: &Palette) -> SharedString {
    drawing("sheen", palette.dark, || {
        if palette.dark {
            // A narrow reflection standing across the hairlines, a weaker one
            // beside it, and the corner nearest the light.
            let band = linear(
                "b",
                (90., 0.),
                (330., 104.),
                &[
                    (0.3, WHITE.alpha(0.)),
                    (0.4, WHITE.alpha(0.028)),
                    (0.465, WHITE.alpha(0.085)),
                    (0.5, WHITE.alpha(0.1)),
                    (0.53, WHITE.alpha(0.075)),
                    (0.6, WHITE.alpha(0.02)),
                    (0.68, WHITE.alpha(0.)),
                    (0.78, WHITE.alpha(0.)),
                    (0.86, WHITE.alpha(0.03)),
                    (0.94, WHITE.alpha(0.)),
                ],
            );
            let corner = radial(
                "c",
                0.,
                0.,
                300.,
                &[
                    (0., WHITE.alpha(0.07)),
                    (0.5, WHITE.alpha(0.02)),
                    (1., WHITE.alpha(0.)),
                ],
            );
            let far = radial(
                "f",
                480.,
                300.,
                300.,
                &[(0., BLACK.alpha(0.28)), (1., BLACK.alpha(0.))],
            );
            format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 480 300"><defs>{band}{corner}{far}</defs><rect width="480" height="300" fill="url(#f)"/><rect width="480" height="300" fill="url(#c)"/><rect width="480" height="300" fill="url(#b)"/></svg>"##
            )
        } else {
            // Blasted metal scatters: one broad pool of light and a slow fall.
            let pool = radial(
                "p",
                40.,
                -30.,
                420.,
                &[
                    (0., WHITE.alpha(0.5)),
                    (0.35, WHITE.alpha(0.24)),
                    (0.7, WHITE.alpha(0.06)),
                    (1., WHITE.alpha(0.)),
                ],
            );
            let far = radial(
                "f",
                500.,
                330.,
                360.,
                &[(0., BLACK.alpha(0.09)), (1., BLACK.alpha(0.))],
            );
            format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 480 300"><defs>{pool}{far}</defs><rect width="480" height="300" fill="url(#f)"/><rect width="480" height="300" fill="url(#p)"/></svg>"##
            )
        }
    })
}

/// The box's metal filling its parent (which is `relative`): the metal's own
/// fall of tone, the light on it and its grain, rounded at the corners.
pub(crate) fn metal(scope: &Scope, radius: Pixels) -> Div {
    let palette = scope.palette;
    let grain = if palette.dark {
        art(BRUSHED, px(1600.), px(256.))
    } else {
        art(BLASTED, px(240.), px(240.))
    };
    div()
        .absolute()
        .inset_0()
        .rounded(radius)
        .bg(linear_gradient(
            135.,
            linear_color_stop(palette.metal_1, 0.),
            linear_color_stop(palette.metal_2, 1.),
        ))
        .child(wash(sheen(palette), radius))
        .child(grain.tiled(radius))
}

/// The cast box's edges and the shadow it throws in the room. Two finishes,
/// two weights (법칙 7): aluminium has a thin bright edge and a pale shadow,
/// dark metal a thick one and a deep shadow.
pub(crate) fn box_edges(palette: &Palette) -> Vec<BoxShadow> {
    if palette.dark {
        vec![
            drop_shadow(0., 34., 64., BLACK.alpha(0.8)),
            drop_shadow(0., 8., 18., BLACK.alpha(0.65)),
        ]
    } else {
        vec![
            drop_shadow(0., 18., 36., BLACK.alpha(0.22)),
            drop_shadow(0., 3., 8., BLACK.alpha(0.18)),
        ]
    }
}

/// The light and shade on the box's rounded edges, over its metal.
pub(crate) fn box_bevel(palette: &Palette) -> Vec<BoxShadow> {
    if palette.dark {
        vec![
            inset_shadow(-5., -6., 12., BLACK.alpha(0.75)),
            inset_shadow(4., 4., 5., WHITE.alpha(0.1)),
            inset_shadow(1.5, 2., 1.5, WHITE.alpha(0.3)),
            inset_shadow(-1., -1., 0., BLACK.alpha(0.5)),
        ]
    } else {
        vec![
            inset_shadow(-3., -3., 6., BLACK.alpha(0.2)),
            inset_shadow(1.5, 1.5, 1.5, WHITE.alpha(0.95)),
            inset_shadow(-1., -1., 0., BLACK.alpha(0.14)),
        ]
    }
}

pub(crate) fn drop_shadow(x: f32, y: f32, blur: f32, color: Tint) -> BoxShadow {
    BoxShadow {
        color: color.into(),
        offset: point(px(x), px(y)),
        blur_radius: px(blur),
        spread_radius: px(0.),
        inset: false,
    }
}

pub(crate) fn inset_shadow(x: f32, y: f32, blur: f32, color: Tint) -> BoxShadow {
    BoxShadow {
        inset: true,
        ..drop_shadow(x, y, blur, color)
    }
}

pub(crate) fn spread(shadow: BoxShadow, by: f32) -> BoxShadow {
    BoxShadow {
        spread_radius: px(by),
        ..shadow
    }
}

/// A soft drawing stretched over its whole parent from one small raster, so
/// a window being resized does not make a new one of its own size each time.
fn wash(svg: SharedString, radius: Pixels) -> Wash {
    Wash { svg, radius }
}

/// How large a wash is rasterized, whatever it covers.
const WASH: (i32, i32) = (480, 300);

struct Wash {
    svg: SharedString,
    radius: Pixels,
}

#[derive(Default)]
struct Washes(HashMap<SharedString, Arc<RenderImage>>);

impl Global for Washes {}

impl Element for Wash {
    type RequestLayoutState = ();
    type PrepaintState = Option<Arc<RenderImage>>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let style = Style {
            position: gpui_kit::Position::Absolute,
            inset: gpui_kit::Edges::all(px(0.).into()),
            size: size(relative(1.).into(), relative(1.).into()),
            ..Style::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        _: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<RenderImage>> {
        if let Some(image) = cx.default_global::<Washes>().0.get(&self.svg) {
            return Some(image.clone());
        }
        let renderer = cx.svg_renderer();
        let parsed = renderer.parse_svg(self.svg.as_bytes()).ok()?;
        let raster = size(DevicePixels(WASH.0), DevicePixels(WASH.1));
        let image = renderer
            .render_parsed(&parsed, SvgSize::ExactSize(raster))
            .ok()?;
        cx.default_global::<Washes>()
            .0
            .insert(self.svg.clone(), image.clone());
        Some(image)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        image: &mut Option<Arc<RenderImage>>,
        window: &mut Window,
        _: &mut App,
    ) {
        if let Some(image) = image.take() {
            // A frame the atlas has no room for is left out.
            let _ = window.paint_image(bounds, bounds, Corners::all(self.radius), image, 0, false);
        }
    }
}

// ---------------------------------------------------------------- laser etching (법칙 9)

/// Rings spreading from a place on the plate, cut by a laser: the sound
/// field round the listening place. `inner` is the first ring's radius;
/// `full` and `gone` are where they start to fade and where the last one is.
pub(crate) fn rings(
    palette: &'static Palette,
    middle: gpui_kit::Point<Pixels>,
    (inner, full, gone): (f32, f32, f32),
    step: f32,
    window: &mut Window,
) {
    let mut radius = inner;
    while radius < gone {
        let fade = 1. - ((radius - full) / (gone - full)).clamp(0., 1.);
        // Eased, so the field dies away instead of ending at a ring.
        let fade = fade * fade * (3. - 2. * fade);
        let ring = |tint: Tint, by: f32, window: &mut Window| {
            let side = px(radius * 2.);
            let origin = middle - point(px(radius - by), px(radius - by));
            window.paint_quad(quad(
                Bounds::new(origin, size(side, side)),
                px(radius),
                gpui_kit::transparent_black(),
                px(1.),
                tint.alpha(tint.a * fade),
                gpui_kit::BorderStyle::Solid,
            ));
        };
        ring(palette.etch_lip, 1., window);
        ring(palette.etch, 0., window);
        radius += step;
    }
}

/// The machine's signal flow as line art: four input jacks gathering into
/// the decoder, two channels fanning out into many (upmix), the listening
/// place with its rings (spatial rendering), one output jack. No words.
pub(crate) fn etched_flow(palette: &'static Palette) -> SharedString {
    drawing("flow", palette.dark, || {
        let mut lines = String::new();
        let mut line = |d: &str| {
            let _ = write!(lines, r##"<path d="{d}"/>"##);
        };
        for y in [30, 62, 94, 126] {
            line(&format!("M51 {y}C110 {y} 120 78 170 78"));
        }
        for (index, y) in [62, 72, 82, 92].into_iter().enumerate() {
            line(&format!("M186 {y}H{}", 236 + index * 10));
        }
        line("M290 70H340");
        line("M290 86H340");
        for index in 0..8 {
            let y = 22 + index * 16;
            let from = if index < 4 { 70 } else { 86 };
            line(&format!("M340 {from}C400 {from} 400 {y} 460 {y}H520"));
        }
        line("M520 22C560 22 560 78 600 78");
        line("M520 134C560 134 560 78 600 78");
        line("M675 69L680 61L685 69");
        line("M744 78H880");
        for y in [30, 62, 94, 126] {
            for r in [11, 4] {
                let _ = write!(lines, r##"<circle cx="40" cy="{y}" r="{r}"/>"##);
            }
        }
        for (x, y, r) in [
            (680, 78, 22.),
            (680, 78, 36.),
            (680, 78, 50.),
            (680, 78, 64.),
            (680, 78, 10.),
            (902, 78, 15.),
            (902, 78, 5.5),
        ] {
            let _ = write!(lines, r##"<circle cx="{x}" cy="{y}" r="{r}"/>"##);
        }
        let _ = write!(
            lines,
            r##"<rect x="170" y="48" width="120" height="60" rx="8"/>"##
        );
        let cut = |tint: Tint, shift: &str| {
            format!(
                r##"<g fill="none" stroke="{tint}" stroke-opacity="{}" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" transform="translate({shift})">{lines}</g>"##,
                tint.a
            )
        };
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 940 156">{}{}</svg>"##,
            cut(palette.etch_lip, "1.4 1.5"),
            cut(palette.etch, "0 0"),
        )
    })
}
