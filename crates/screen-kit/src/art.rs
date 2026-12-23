use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use gpui_kit::{
    App, Bounds, Corners, DevicePixels, Element, ElementId, Global, GlobalElementId,
    InspectorElementId, LayoutId, Length, Pixels, Point, RenderImage, SharedString, Size, Style,
    SvgSize, Window, px, size,
};

/// Rasters kept before the ones no frame has asked for lately are dropped.
/// A pedal face shows about sixty; turning a knob makes a few more.
const KEPT: usize = 512;

type Key = (u64, Size<DevicePixels>);

/// Every drawing rasterized so far, by its SVG and its size on the display.
#[derive(Default)]
struct Rasters {
    made: HashMap<Key, (Arc<RenderImage>, u64)>,
    clock: u64,
}

impl Global for Rasters {}

/// A drawing written as SVG, in its full colours: radial gradients, blurs and
/// noise, which GPUI does not paint itself. It is rasterized once for each
/// size and display scale, so give the parts that move a drawing of their own
/// and keep numbers that change all the time out of the SVG.
///
/// `width` and `height` are its size in the layout. The SVG needs a `viewBox`
/// or a size of the same shape.
pub fn art(
    svg: impl Into<SharedString>,
    width: impl Into<Pixels>,
    height: impl Into<Pixels>,
) -> Art {
    Art {
        svg: svg.into(),
        size: size(width.into(), height.into()),
        tile: None,
        radii: Corners::default(),
    }
}

#[derive(Clone, Debug)]
pub struct Art {
    svg: SharedString,
    size: Size<Pixels>,
    /// Fills this much of the parent with copies side by side.
    tile: Option<Length>,
    radii: Corners<Pixels>,
}

impl Art {
    /// Fills the parent (which must be `relative`) with copies side by side,
    /// for a grain. `radius` rounds the filled area, which `overflow_hidden`
    /// cannot: GPUI clips to rectangles.
    pub fn tiled(mut self, radius: impl Into<Pixels>) -> Self {
        self.tile = Some(gpui_kit::relative(1.).into());
        self.radii = Corners::all(radius.into());
        self
    }

    /// Paints it at `corner` in a `canvas` or a [`crate::moving`] part.
    pub fn paint_at(&self, corner: Point<Pixels>, window: &mut Window, cx: &mut App) {
        if let Some(image) = self.raster(window, cx) {
            let bounds = Bounds::new(corner, self.size);
            // An image the atlas has no room for is left out.
            let _ = window.paint_image(bounds, bounds, self.radii, image, 0, false);
        }
    }

    fn raster(&self, window: &mut Window, cx: &mut App) -> Option<Arc<RenderImage>> {
        let scale = window.scale_factor();
        let device = self
            .size
            .map(|side| DevicePixels((f32::from(side) * scale).round().max(1.) as i32));
        let mut hasher = DefaultHasher::new();
        self.svg.hash(&mut hasher);
        let key = (hasher.finish(), device);

        let rasters = cx.default_global::<Rasters>();
        rasters.clock += 1;
        let now = rasters.clock;
        if let Some((image, used)) = rasters.made.get_mut(&key) {
            *used = now;
            return Some(image.clone());
        }
        let renderer = cx.svg_renderer();
        let parsed = renderer
            .parse_svg(self.svg.as_bytes())
            .inspect_err(|error| debug_assert!(false, "art: {error}: {}", self.svg))
            .ok()?;
        let image = renderer
            .render_parsed(&parsed, SvgSize::ExactSize(device))
            .ok()?;
        let rasters = cx.default_global::<Rasters>();
        rasters.made.insert(key, (image.clone(), now));
        if rasters.made.len() > KEPT {
            let mut ages: Vec<u64> = rasters.made.values().map(|(_, used)| *used).collect();
            ages.sort_unstable();
            let oldest = ages[ages.len() / 4];
            let mut gone = Vec::new();
            rasters.made.retain(|_, (image, used)| {
                let keep = *used > oldest;
                if !keep {
                    gone.push(image.clone());
                }
                keep
            });
            for image in gone {
                // The texture goes with it; an image that is not in the atlas
                // has none.
                let _ = window.drop_image(image);
            }
        }
        Some(image)
    }
}

impl Element for Art {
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
        let mut style = Style::default();
        match self.tile {
            Some(full) => {
                style.position = gpui_kit::Position::Absolute;
                style.inset = gpui_kit::Edges::all(px(0.).into());
                style.size = size(full, full);
            }
            None => {
                style.size = self.size.map(Into::into);
                style.flex_shrink = 0.;
            }
        }
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<RenderImage>> {
        self.raster(window, cx)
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
        let Some(image) = image.take() else { return };
        // A frame the atlas has no room for is left out.
        if self.tile.is_none() {
            let _ = window.paint_image(bounds, bounds, self.radii, image, 0, false);
            return;
        }
        // Whole device pixels, so the copies meet without a seam.
        let step = self.size.map(|side| window.pixel_snap(side));
        // The first and the last copy show equally much, at least half, so
        // neither is too narrow to carry a rounded corner.
        let start = |from: Pixels, length: Pixels, step: Pixels| {
            let whole = (length / step).floor();
            let rest = length - step * whole;
            if whole < 1. || rest <= px(0.5) {
                from
            } else {
                from - window.pixel_snap((step - rest) * 0.5)
            }
        };
        let first = gpui_kit::point(
            start(bounds.left(), bounds.size.width, step.width),
            start(bounds.top(), bounds.size.height, step.height),
        );
        let end = bounds.bottom_right() - gpui_kit::point(px(0.5), px(0.5));
        let mut top = first.y;
        while top < end.y {
            let mut left = first.x;
            while left < end.x {
                let tile = Bounds::new(gpui_kit::point(left, top), step);
                let (first_x, first_y) = (left == first.x, top == first.y);
                let last_x = left + step.width >= end.x;
                let last_y = top + step.height >= end.y;
                let at = |x: bool, y: bool, radius: Pixels| if x && y { radius } else { px(0.) };
                let radii = Corners {
                    top_left: at(first_x, first_y, self.radii.top_left),
                    top_right: at(last_x, first_y, self.radii.top_right),
                    bottom_left: at(first_x, last_y, self.radii.bottom_left),
                    bottom_right: at(last_x, last_y, self.radii.bottom_right),
                };
                let _ = window.paint_image(bounds, tile, radii, image.clone(), 0, false);
                left += step.width;
            }
            top += step.height;
        }
    }
}
