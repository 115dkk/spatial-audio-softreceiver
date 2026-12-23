//! Listener-centred map geometry. Work in drawing units until the skin scales it.
use crate::Text;
use ssr_types::{DirectionView, status::SceneObject};
use std::f64::consts::PI;

pub const UP_Z: f64 = 0.25;
pub const DOWN_Z: f64 = -0.25;
pub const MAP_POOL: usize = 4 * 64;
/// Elevation class, shared by directions and objects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Height {
    Flat,
    Up,
    Down,
}
/// The boundary belongs to the elevated or lower ring.
pub fn height_of(z: impl Into<f64>) -> Height {
    let z = z.into();
    if z >= UP_Z {
        Height::Up
    } else if z <= DOWN_Z {
        Height::Down
    } else {
        Height::Flat
    }
}
/// Use elevation, not the projected distance from the listener.
pub fn direction_height(direction: &DirectionView) -> Height {
    height_of(direction_vector(direction).2)
}
/// Unit vector: azimuth grows leftward from the front.
pub fn direction_vector(d: &DirectionView) -> (f64, f64, f64) {
    let (sa, ca) = f64::from(d.azimuth_deg).to_radians().sin_cos();
    let (se, ce) = f64::from(d.elevation_deg).to_radians().sin_cos();
    (-sa * ce, ca * ce, se)
}
/// Square drawing, horizon radius and label clearances in the same units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapGeometry {
    pub size: f64,
    pub radius: f64,
    pub gap: f64,
    pub listener_clear: f64,
    pub em: f64,
    pub point_radius: f64,
}
/// Standard, console and pedal direction geometry. Pedal objects use a smaller field.
pub const MAP_GEOMETRY: MapGeometry = MapGeometry {
    size: 300.,
    radius: 112.,
    gap: 18.,
    listener_clear: 28.,
    em: 18.,
    point_radius: 8.,
};
pub const CONSOLE_GEOMETRY: MapGeometry = MapGeometry {
    em: 12.,
    ..MAP_GEOMETRY
};
pub const PEDAL_GEOMETRY: MapGeometry = MapGeometry {
    radius: 114.,
    gap: 20.,
    point_radius: 9.,
    ..CONSOLE_GEOMETRY
};
pub const PEDAL_FIELD: MapGeometry = MapGeometry {
    radius: 96.,
    ..PEDAL_GEOMETRY
};
/// Front points up; vectors longer than the horizon stop at the ring.
pub fn to_plane(g: MapGeometry, x: f64, y: f64) -> (f64, f64) {
    let center = g.size / 2.;
    let scale = 1. / x.hypot(y).max(1.);
    (center + x * scale * g.radius, center - y * scale * g.radius)
}
/// Estimated advance in em, with one full em for Hangul.
pub fn name_width(name: &str) -> f64 {
    name.chars()
        .map(|c| match c {
            c if "iljftrI1.,:;!|()[]' ".contains(c) => 0.34,
            'm' | 'w' | 'M' | 'W' => 0.86,
            'A'..='Z' => 0.66,
            '0'..='9' => 0.6,
            'a'..='z' => 0.56,
            _ => 1.,
        })
        .sum()
}
/// `cx,cy` mark the direction and `x,y` the centre of its name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedDirection<'a> {
    pub direction: &'a DirectionView,
    pub height: Height,
    pub cx: f64,
    pub cy: f64,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy)]
struct Rect {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
}
impl Rect {
    fn overlap(self, b: Self) -> f64 {
        (self.x1.min(b.x1) - self.x0.max(b.x0)).max(0.)
            * (self.y1.min(b.y1) - self.y0.max(b.y0)).max(0.)
    }
    fn distance(self, x: f64, y: f64) -> f64 {
        (self.x0 - x)
            .max(0.)
            .max(x - self.x1)
            .hypot((self.y0 - y).max(0.).max(y - self.y1))
    }
}

/// Place names in channel order so the front channels have first choice.
pub fn place_directions(directions: &[DirectionView], g: MapGeometry) -> Vec<PlacedDirection<'_>> {
    place_directions_with(directions, g, |name| name_width(name) * g.em)
}
/// `measure` returns the actual advance in drawing units at `g.em`, without padding.
pub fn place_directions_with(
    directions: &[DirectionView],
    g: MapGeometry,
    mut measure: impl FnMut(&str) -> f64,
) -> Vec<PlacedDirection<'_>> {
    const FREE: f64 = 1e-6;
    let points: Vec<_> = directions
        .iter()
        .map(|d| {
            let (x, y, z) = direction_vector(d);
            let (cx, cy) = to_plane(g, x, y);
            let height = height_of(z);
            let length = x.hypot(y);
            let sign = if height == Height::Up && length * g.radius - g.gap > g.listener_clear {
                -1.
            } else {
                1.
            };
            let (ux, uy) = if length < 0.05 {
                (0., 1.)
            } else {
                (sign * x / length, -sign * y / length)
            };
            (cx, cy, ux, uy, height)
        })
        .collect();
    let pad = (g.em * 0.08).max(1.);
    let step = g.em * 1.1;
    let bounds = Rect {
        x0: 1.,
        y0: 1.,
        x1: g.size - 1.,
        y1: g.size - 1.,
    };
    let mut placed = Vec::with_capacity(points.len());
    directions
        .iter()
        .enumerate()
        .map(|(i, direction)| {
            let (cx, cy, ux, uy, height) = points[i];
            let w = measure(&direction.name) + 2. * pad;
            let h = g.em + pad;
            let along = |d| (cx + ux * d, cy + uy * d);
            let preferred = uy.atan2(ux);
            // Try the usual side twice, then search in alternating 15 degree steps.
            let around = [0., step / 2., step].into_iter().flat_map(|far| {
                let turns = std::iter::once(0)
                    .chain((1..12).flat_map(|n| [n, -n]))
                    .chain([12]);
                turns.map(move |turn| {
                    let (sin, cos) = (preferred + f64::from(turn) * PI / 12.).sin_cos();
                    let edge = |size: f64, v: f64| {
                        if v.abs() < 1e-9 {
                            f64::INFINITY
                        } else {
                            size / 2. / v.abs()
                        }
                    };
                    let reach = edge(w, cos).min(edge(h, sin)) + g.point_radius + far;
                    (cx + cos * reach, cy + sin * reach)
                })
            });
            let mut best: Option<(f64, Rect, f64, f64)> = None;
            for (x, y) in [along(g.gap), along(g.gap + step)]
                .into_iter()
                .chain(around)
            {
                let rect = Rect {
                    x0: x - w / 2.,
                    x1: x + w / 2.,
                    y0: y - h / 2.,
                    y1: y + h / 2.,
                };
                let mut cost = (w * h - rect.overlap(bounds)) * 4.;
                for &other in &placed {
                    cost += rect.overlap(other) * 2.;
                }
                let mut nearest = f64::INFINITY;
                for (j, &(px, py, ..)) in points.iter().enumerate() {
                    if i == j {
                        continue;
                    }
                    nearest = nearest.min((x - px).hypot(y - py));
                    cost += (g.point_radius - rect.distance(px, py)).max(0.) * g.em;
                }
                cost += (14. - rect.distance(g.size / 2., g.size / 2.)).max(0.) * g.em;
                // Do not let a name read as another direction's.
                if nearest < (x - cx).hypot(y - cy) {
                    cost += g.em * 2.;
                }
                if best.is_none_or(|(old, ..)| cost < old - FREE) {
                    best = Some((cost, rect, x, y));
                }
                if cost < FREE {
                    break;
                }
            }
            let (_, rect, x, y) = best.expect("two preferred positions");
            placed.push(rect);
            PlacedDirection {
                direction,
                height,
                cx,
                cy,
                x,
                y,
            }
        })
        .collect()
}

/// Linear display range from -60 dBFS to full scale.
pub fn strength(level_dbfs: f32) -> f64 {
    ((f64::from(level_dbfs) + 60.) / 60.).clamp(0., 1.)
}
/// Preserve the scene's order for continuous maps, or reserve scarce lenses for louder objects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectOrder {
    Scene,
    LoudestFirst,
}
/// An object's location and intensity before the skin chooses a mark.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedObject<'a> {
    pub object: &'a SceneObject,
    pub cx: f64,
    pub cy: f64,
    pub height: Height,
    pub strength: f64,
}
/// Project the scene without mutating it. Equal levels keep their original order.
pub fn place_objects(
    scene: &[SceneObject],
    g: MapGeometry,
    order: ObjectOrder,
) -> Vec<PlacedObject<'_>> {
    let mut out: Vec<_> = scene
        .iter()
        .map(|object| {
            let (cx, cy) = to_plane(g, object.x.into(), object.y.into());
            PlacedObject {
                object,
                cx,
                cy,
                height: height_of(object.z),
                strength: strength(object.level_dbfs),
            }
        })
        .collect();
    if order == ObjectOrder::LoudestFirst {
        out.sort_by(|a, b| b.object.level_dbfs.total_cmp(&a.object.level_dbfs));
    }
    out
}
/// Keep the lower legend visible after the first low object, so it does not
/// blink at meter frequency. Directions alone do not latch it across layouts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BelowLegend {
    objects_below: bool,
}

impl BelowLegend {
    /// Start with a fresh legend when opening a map.
    pub fn show_below(&mut self, directions: &[DirectionView], scene: &[SceneObject]) -> bool {
        self.objects_below |= scene.iter().any(|o| height_of(o.z) == Height::Down);
        self.objects_below
            || directions
                .iter()
                .any(|d| direction_height(d) == Height::Down)
    }
}

/// Map caption, keeping off and a silent scene separate.
pub fn object_status(t: &Text, running: bool, count: usize) -> String {
    let p = &t.profile;
    match (running, count) {
        (false, _) => p.map_off.into(),
        (_, 0) => p.map_objects_none.into(),
        (_, 1) => p.map_objects_one.into(),
        _ => (p.map_objects_many)(&count),
    }
}
