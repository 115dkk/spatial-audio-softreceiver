#![forbid(unsafe_code)]

use screen_fixtures::snapshot;
use screen_model::{
    map::*,
    profile::{LAYOUTS, channel_table},
};
use ssr_types::{
    DirectionId, DirectionView,
    app::{AsioLayout, Language, Skin, SpeakerLayout},
};

const GEOMETRIES: [MapGeometry; 3] = [MAP_GEOMETRY, PEDAL_GEOMETRY, CONSOLE_GEOMETRY];
fn directions(layout: SpeakerLayout) -> Vec<DirectionView> {
    layout
        .speakers()
        .iter()
        .filter_map(|s| s.angles().map(|angles| (s.name(), angles)))
        .enumerate()
        .map(|(i, (name, (azimuth_deg, elevation_deg)))| DirectionView {
            id: DirectionId(i as u16),
            name: name.into(),
            azimuth_deg,
            elevation_deg,
        })
        .collect()
}

#[test]
fn height_and_projection_use_the_listener_axes() {
    use Height::*;
    assert_eq!(
        [0., 0.2, -0.2, 0.25, 0.707, -0.25, -0.5].map(height_of),
        [Flat, Flat, Flat, Up, Up, Down, Down]
    );
    let mut d = directions(SpeakerLayout::Stereo).remove(0);
    assert_eq!(
        [0., 30., 45., 90., -30.].map(|v| {
            d.elevation_deg = v;
            direction_height(&d)
        }),
        [Flat, Up, Up, Up, Down]
    );
    assert_eq!(to_plane(MAP_GEOMETRY, 2., 0.), (262., 150.));
    assert_eq!(to_plane(MAP_GEOMETRY, 0., 1.), (150., 38.));
    assert_eq!(to_plane(PEDAL_FIELD, 0., -1.), (150., 246.));
    assert_eq!(name_width("가"), 1.);
    assert_eq!(name_width("Wi"), 1.2);
}

#[test]
fn sparse_maps_keep_the_first_choice_in_every_skin() {
    for lang in [Language::Ko, Language::En] {
        for dirs in [
            directions(SpeakerLayout::Stereo),
            directions(SpeakerLayout::Surround714),
            directions(SpeakerLayout::Surround514),
            snapshot("running", lang).unwrap().profile.directions,
            snapshot("ready-speakers", lang).unwrap().profile.directions,
        ] {
            for g in GEOMETRIES {
                let placed = place_directions(&dirs, g);
                for p in &placed {
                    let (x, y, z) = direction_vector(p.direction);
                    let length = x.hypot(y);
                    let sign = if z >= 0.25 && length * g.radius - g.gap > g.listener_clear {
                        -1.
                    } else {
                        1.
                    };
                    let distance = g.radius + sign * g.gap / length;
                    assert!((p.x - (g.size / 2. + x * distance)).abs() < 1e-6);
                    assert!((p.y - (g.size / 2. - y * distance)).abs() < 1e-6);
                }
                let mut n = 0;
                let measured = place_directions_with(&dirs, g, |name| {
                    n += 1;
                    name_width(name) * g.em
                });
                assert_eq!(n, dirs.len());
                assert_eq!(placed, measured);
            }
        }
    }
}

#[test]
fn dense_names_neither_overlap_nor_cover_another_direction() {
    use SpeakerLayout::*;
    for layout in [
        Surround916,
        Surround131,
        Surround222,
        Surround24110,
        Surround302,
    ] {
        let dirs = directions(layout);
        for g in GEOMETRIES {
            let placed = place_directions(&dirs, g);
            for p in &placed {
                let w = name_width(&p.direction.name) * g.em / 2.;
                let h = g.em / 2.;
                assert!(
                    p.x >= w && p.y >= h && p.x + w <= g.size && p.y + h <= g.size,
                    "{} {}",
                    layout.name(),
                    p.direction.name
                );
                for q in &placed {
                    if p.direction.id == q.direction.id {
                        continue;
                    }
                    let other = name_width(&q.direction.name) * g.em / 2.;
                    assert!(
                        (p.x - q.x).abs() >= w + other || (p.y - q.y).abs() >= g.em,
                        "{}: {} and {}",
                        layout.name(),
                        p.direction.name,
                        q.direction.name
                    );
                    let dx = ((p.x - q.cx).abs() - w).max(0.);
                    let dy = ((p.y - q.cy).abs() - h).max(0.);
                    assert!(dx.hypot(dy) > g.point_radius * 0.5);
                }
            }
        }
    }
}

#[test]
fn layouts_keep_subwoofers_out_of_directions_but_in_the_channel_table() {
    assert_eq!(
        LAYOUTS.map(|l| l.name()),
        [
            "2.0", "2.1", "4.0", "5.1", "7.1", "5.1.2", "5.1.4", "7.1.2", "7.1.4", "9.1", "9.1.4",
            "9.1.6", "13.1", "22.2", "24.1.10", "30.2"
        ]
    );
    assert_eq!(AsioLayout::ALL.len(), 11);
    for layout in LAYOUTS {
        let expected: usize = layout
            .name()
            .split('.')
            .map(|n| n.parse::<usize>().unwrap())
            .sum();
        assert_eq!(layout.speakers().len(), expected);
        let subwoofers = layout
            .name()
            .split('.')
            .nth(1)
            .unwrap()
            .parse::<usize>()
            .unwrap();
        assert_eq!(directions(layout).len() + subwoofers, expected);
    }
    for lang in [Language::Ko, Language::En] {
        let t = ssr_i18n::screen_text(lang, Skin::Standard);
        let s = snapshot("ready-speakers-30-2", lang).unwrap();
        assert_eq!(s.profile.directions, directions(SpeakerLayout::Surround302));
        let rows = channel_table(t, &s);
        assert_eq!(rows.len(), 32);
        assert_eq!(
            rows.iter()
                .filter(|r| r.tag == Some(t.profile.subwoofer))
                .count(),
            2
        );
        assert_eq!(rows.last().unwrap().channel, 32);
        assert_eq!(
            s.profile
                .directions
                .iter()
                .filter(|d| direction_height(d) == Height::Down)
                .count(),
            3
        );
        assert_eq!(
            snapshot("ready-headphones-24-1-10", lang)
                .unwrap()
                .profile
                .directions
                .len(),
            34
        );
    }
}

#[test]
fn scene_order_and_lens_priority_are_distinct() {
    assert_eq!(
        [-80., -60., -30., 0., 3.].map(strength),
        [0., 0., 0.5, 1., 1.]
    );
    for lang in [Language::Ko, Language::En] {
        let t = ssr_i18n::screen_text(lang, Skin::Standard);
        let e = snapshot("running-headphones-22-2", lang)
            .unwrap()
            .engine
            .unwrap();
        let mut legend = BelowLegend::default();
        assert!(legend.show_below(&e.directions, &[]));
        assert!(!legend.show_below(&directions(SpeakerLayout::Surround714), &[]));
        assert!(legend.show_below(&[], &e.scene));
        assert!(legend.show_below(&[], &[]));
        let scene = place_objects(&e.scene, MAP_GEOMETRY, ObjectOrder::Scene);
        assert_eq!(scene.len(), 8);
        assert_eq!(scene.iter().filter(|m| m.height == Height::Down).count(), 3);
        assert_eq!(scene[0].cy, 38.);
        assert!(scene[1].cx < scene[2].cx);
        assert!(scene[1].strength > scene[2].strength);
        let loud = place_objects(&e.scene, PEDAL_FIELD, ObjectOrder::LoudestFirst);
        assert!(
            loud.windows(2)
                .all(|pair| pair[0].strength >= pair[1].strength)
        );
        assert_ne!(loud[3].object.index, scene[3].object.index);
        assert_eq!(object_status(t, false, 8), t.profile.map_off);
        assert_eq!(object_status(t, true, 0), t.profile.map_objects_none);
        assert_eq!(object_status(t, true, 1), t.profile.map_objects_one);
        assert_eq!(object_status(t, true, 8), (t.profile.map_objects_many)(&8));
    }
}
