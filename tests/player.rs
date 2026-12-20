// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
use smile::*;
const GAUGE: &str = include_str!("../art/gauge.svg");
fn xml(body: &str) -> String {
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 200">{body}</svg>"#)
}
fn event(at: i64, id: &str, change: Change) -> Input<'_> {
    Input { at, id, change }
}

#[test]
fn host_and_child_keep_separate_time() {
    let s = Scene::parse(GAUGE).unwrap();
    let mut p = s.player();
    let mut q = s.player();
    let batch = [
        event(1000, "ping", Change::Begin),
        event(1020, "hand", Change::Rotate(37.)),
    ];
    for _ in 0..2 {
        p.reset();
        q.reset();
        for t in 0..=1060 {
            let events = match t {
                1000 => &batch[..1],
                1020 => &batch[1..],
                _ => &[],
            };
            q.advance(t, 200., 200., events).unwrap();
        }
        assert_eq!(p.advance(1060, 200., 200., &batch), Ok(Wake::Continuous));
        assert_eq!(p.rows(), q.rows());
        let pulse = p
            .rows()
            .iter()
            .position(|r| r[6] == 1. && r[8] == 50.)
            .unwrap();
        let pose = p.rows()[pulse];
        assert_eq!(pose[9], 8.);
        assert!((pose[1] - 37f32.to_radians().sin()).abs() < 0.00001);
        p.advance(1090, 200., 200., &[event(1070, "ping", Change::Begin)])
            .unwrap();
        assert_eq!(p.rows()[pulse][9], 4.);
        assert_eq!(&p.rows()[pulse][..6], &pose[..6]);
        assert_eq!(q.rows()[pulse][9], 8.);
        for (t, expected) in [(1170, 2.), (1270, 12.)] {
            p.advance(t, 200., 200., &[]).unwrap();
            assert_eq!(p.rows()[pulse][9], expected);
        }
    }
}
#[test]
fn delayed_repeat_remove() {
    let mut p=Scene::parse(&xml(r#"<circle r="7"><animate attributeName="r" begin="0.1s" values="1;9" dur="10ms" repeatCount="2"/></circle>"#)).unwrap().player();
    for (t, r, w) in [
        (99, 7., Wake::At(100)),
        (100, 1., Wake::Continuous),
        (105, 5., Wake::Continuous),
        (110, 1., Wake::Continuous),
        (120, 7., Wake::Idle),
    ] {
        assert_eq!(p.advance(t, 200., 200., &[]), Ok(w));
        assert_eq!(p.rows()[0][9], r)
    }
}
#[test]
fn atomic_invalid_batches() {
    let s = Scene::parse(GAUGE).unwrap();
    let mut p = s.player();
    let mut q = s.player();
    p.advance(4, 200., 200., &[]).unwrap();
    let a = event(5, "hand", Change::Rotate(10.));
    for bad in [
        event(4, "ping", Change::Begin),
        event(6, "hand", Change::Begin),
        event(7, "hand", Change::Rotate(f32::NAN)),
        event(11, "ping", Change::Begin),
    ] {
        assert!(p.advance(10, 200., 200., &[a, bad]).is_err());
    }
    assert!(p.advance(10, 200., 200., &[a; 65]).is_err());
    assert!(p.advance(3, 200., 200., &[]).is_err());
    p.advance(10, 200., 200., &[]).unwrap();
    q.advance(10, 200., 200., &[]).unwrap();
    assert_eq!(p.rows(), q.rows());
}
#[test]
fn asymmetric_view() {
    let mut p=Scene::parse(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="10 20 100 50"><g transform="translate(10 20)"><g transform="rotate(90 5 5)"><circle cx="5" cy="0" r="1"/></g></g></svg>"#).unwrap().player();
    p.advance(0, 300., 200., &[]).unwrap();
    let r = p.rows()[2];
    assert!((r[0] * 5. + r[4] - 30.).abs() < 0.001);
    assert!((r[1] * 5. + r[5] - 40.).abs() < 0.001);
}
#[test]
fn reject_neighbours() {
    for bad in [
        r#"<script/>"#,
        r#"<circle r="NaN"/>"#,
        r#"<circle r="-1"/>"#,
        r#"<g id="x"/><g id="x"/>"#,
        r#"<g style="display:none"/>"#,
        r#"<path d="M0,0X"/>"#,
        r#"<g xmlns="urn:other"/>"#,
        r#"<circle r="0"><animate attributeName="r" values="1;2" dur="0.0001s"/></circle>"#,
    ] {
        assert!(Scene::parse(&xml(bad)).is_err(), "{bad}");
    }
}
#[test]
fn lifetime_and_budgets() {
    let h = r#"<circle r="4"><animate attributeName="r" values="0;10" dur="2s" repeatCount="indefinite"/></circle>"#;
    assert!(Scene::parse(&xml(&h.repeat(129))).is_err());
    let mut p = Scene::parse(&xml(&h.repeat(128))).unwrap().player();
    let ptr = p.rows().as_ptr();
    for i in 0..10000 {
        p.advance(i * 100, 360., 360., &[]).unwrap();
    }
    assert_eq!(p.rows().as_ptr(), ptr);
    assert_eq!(p.rows()[127][9], 9.5);
}

#[test]
fn restart_rules() {
    for (mode, expected) in [
        ("always", [4., 4.]),
        ("whenNotActive", [9., 4.]),
        ("never", [9., 12.]),
    ] {
        let mut p=Scene::parse(&xml(&format!(r#"<circle r="0"><animate id="ping" begin="indefinite" attributeName="r" restart="{mode}" values="2;12" dur="100ms" fill="freeze"/></circle>"#))).unwrap().player();
        for (t, at, value) in [(10, 10, 2.), (80, 60, expected[0]), (220, 200, expected[1])] {
            p.advance(t, 200., 200., &[event(at, "ping", Change::Begin)])
                .unwrap();
            assert_eq!(p.rows()[0][9], value, "{mode}")
        }
    }
}
#[test]
fn discrete_set_and_spline() {
    let mut p=Scene::parse(&xml(r#"<circle r="1">
    <animate attributeName="r" values="0;10" dur="1s" calcMode="spline" keySplines="0.42 0 1 1" fill="freeze"/>
    <animate attributeName="cx" values="10;20;30" keyTimes="0;0.1;0.7" calcMode="discrete" dur="2s"/>
    <set attributeName="cy" begin="1s" dur="100ms" to="9"/></circle>"#)).unwrap().player();
    p.advance(500, 100., 100., &[]).unwrap();
    assert!((p.rows()[0][9] - 3.15357).abs() < 0.001);
    assert_eq!(p.rows()[0][7], 20.);
    assert_eq!(p.advance(1000, 100., 100., &[]), Ok(Wake::At(1100)));
    assert_eq!(p.rows()[0][8], 9.);
    assert_eq!(p.advance(1100, 100., 100., &[]), Ok(Wake::At(1400)));
    assert_eq!(p.rows()[0][8], 0.);
    assert_eq!(p.advance(1400, 100., 100., &[]), Ok(Wake::At(2000)));
    assert_eq!(p.rows()[0][7], 30.);
    assert_eq!(p.advance(2000, 100., 100., &[]), Ok(Wake::Idle));
}
#[test]
fn styles_geometry_and_collisions() {
    let mut p = Scene::parse(&xml(
        r##"<g id="p" transform="rotate(5)" fill="#ff0044" stroke-linecap="square">
    <animateTransform attributeName="transform" type="scale" values="1;3" dur="1s" begin="-500ms"/>
    <rect x="1" y="2" width="8" height="12" rx="3" id="r">
    <animate attributeName="fill-opacity" from="0" to="1" dur="1s"/></rect>
    <polygon points="0,0 1,0 1,1"/><polyline points="0 0 2 4"/>
    <path d="m0 0h3v2a1 1 0 0 0 3 4s2 3 5 8t6 7z"/></g>"##,
    ))
    .unwrap()
    .player();
    for e in [
        event(0, "p", Change::Rotate(0.)),
        event(0, "r", Change::FillOpacity(0.5)),
    ] {
        assert_eq!(
            p.advance(0, 200., 200., &[e]),
            Err("property already animated")
        )
    }
    p.advance(0, 200., 200., &[]).unwrap();
    assert_eq!(p.rows()[1][0], 2.);
    assert_eq!(p.rows()[1][11], 0xff0044 as f32);
    assert_eq!(p.rows()[1][16], 2.);
    assert_eq!(p.rows()[1][23], 3.);
    assert_eq!(p.rows()[1][12], 0.);
}
#[test]
fn invalid_feature_combinations() {
    for bad in [
        r#"<rect width="-3" height="1"/>"#,
        r#"<polygon points="0,1,2"/>"#,
        r#"<ellipse rx="3"/>"#,
        r#"<g stroke-linejoin="arcs"/>"#,
        r#"<g stroke-dasharray="0 0"/>"#,
        r#"<g transform="scale(99)"/>"#,
        r#"<g><animateTransform attributeName="transform" type="rotate" values="0;1 2" dur="1s"/></g>"#,
        r#"<circle r="2"><set attributeName="r" to="2" dur="1s"/><animate attributeName="r" from="2" to="3" dur="1s"/></circle>"#,
    ] {
        assert!(Scene::parse(&xml(bad)).is_err(), "{bad}")
    }
    for bad in [
        "restart='sometimes'",
        "calcMode='other'",
        "keyTimes='0;0.9'",
        "keyTimes='0;NaN'",
        "keySplines='0 0 1 1'",
        "calcMode='spline' keySplines='0 1 2 3'",
        "additive='sum'",
        "begin='button.click'",
    ] {
        assert!(
            Scene::parse(&xml(&format!(
                "<circle r='1'><animate attributeName='r' dur='1s' values='1;3' {bad}/></circle>"
            )))
            .is_err(),
            "{bad}"
        )
    }
}
#[test]
fn integer_wake_matches_dense_sampling() {
    let s=Scene::parse(&xml(r#"<circle r="1"><animate attributeName="r" calcMode="discrete" keyTimes="0;0.07;0.08" values="1;2;3" dur="100ms"/></circle>"#)).unwrap();
    let mut p = s.player();
    let mut q = s.player();
    let mut next = Wake::At(0);
    for t in 0..=100 {
        if next == Wake::At(t) {
            next = p.advance(t, 100., 100., &[]).unwrap()
        }
        q.advance(t, 100., 100., &[]).unwrap();
        assert_eq!(p.rows(), q.rows());
        if t == 7 {
            assert_eq!(p.rows()[0][9], 2.)
        }
    }
}
#[test]
fn bound_before_path_expansion() {
    for d in [
        "M0 0zZ",
        "M0 0A8192 1 0 0 0 0 8000",
        "M0 0A1 1e-30 0 0 0 0 10",
        &format!("M0 0{}", "L1 0".repeat(1024)),
    ] {
        assert!(Scene::parse(&xml(&format!("<path d='{d}'/>"))).is_err())
    }
}

#[test]
fn instance_scope_and_limits() {
    let scene = Scene::parse(include_str!("../art/use.svg")).unwrap();
    let mut p = scene.player();
    assert!(
        p.advance(0, 200., 200., &[event(0, "dot", Change::FillOpacity(0.))])
            .is_err()
    );
    p.advance(0, 200., 200., &[]).unwrap();
    assert_eq!(p.rows()[2][4], 55.);
    assert_eq!(p.rows()[5][4], 145.);
    assert_ne!(p.rows()[2][11], p.rows()[5][11]);
    for bad in [
        "<use href='#missing'/>",
        "<defs><g id='x'><use href='#x'/></g></defs><use href='#x'/>",
        "<defs><symbol id='x' viewBox='0 0 0 0'/></defs><use href='#x' width='5' height='5'/>",
        "<defs><circle id='a' r='3'/></defs><use href='other.svg#a'/>",
        &format!(
            "<defs><g id='x'>{}</g></defs>{}",
            "<circle r='1'/>".repeat(32),
            "<use href='#x'/>".repeat(12)
        ),
    ] {
        assert!(Scene::parse(&xml(bad)).is_err(), "{bad}")
    }
}

#[test]
fn static_paint_is_shared_and_bounded() {
    let scene = Scene::parse(include_str!("../art/layered.svg")).unwrap();
    let index = (0..scene.cost().0)
        .find(|&i| scene.pixels(i).is_some())
        .unwrap();
    let data = scene.pixels(index).unwrap();
    assert!(!data.is_empty() && data.len() < 400 * 400 * 4);
    let mut p = scene.player();
    for t in 0..500 {
        let w = 200. + t as f32;
        p.advance(t, w, w, &[]).unwrap();
        assert_eq!(data.as_ptr(), scene.pixels(index).unwrap().as_ptr());
        assert_eq!(p.rows()[index][..6], p.rows()[index + 1][..6]);
    }
    for bad in [
        "<rect width='1' height='1' fill='url(#missing)'/>",
        "<circle r='2' opacity='1.1'><set attributeName='r' to='3' dur='1s'/></circle>",
        "<circle r='1' style='mix-blend-mode:multiply'/>",
        "<circle r='1' fill='url(file:///tmp/test)'/>",
        &format!(
            "<defs><linearGradient id='p'><stop offset='0' stop-color='red'/></linearGradient></defs>{}",
            "<circle r='10' fill='url(#p)'/>".repeat(5)
        ),
    ] {
        assert!(Scene::parse(&xml(bad)).is_err(), "{bad}")
    }
}

#[test]
fn reject_unsafe_effects() {
    for bad in [
        "<defs><mask id='m'><circle r='3' mask='url(#m)'/></mask></defs>",
        "<defs><filter id='f'><feImage href='file:///tmp/a'/></filter></defs>",
        "<defs><filter id='f'><feGaussianBlur stdDeviation='999'/></filter></defs>",
        "<defs><filter id='f'><feColorMatrix values='1 0 0'/></filter></defs>",
        "<defs><clipPath id='x'><circle r='3'/></clipPath></defs><circle r='2' mask='url(#x)'/>",
        "<circle r='2' clip-path='url(https://example.org)'/>",
    ] {
        assert!(
            Scene::parse(&xml(&format!("{bad}<circle r='1'/>"))).is_err(),
            "{bad}"
        )
    }
}

#[test]
fn partial_end_and_wake() {
    for fill in ["freeze", "remove"] {
        let mut p=Scene::parse(&xml(&format!("<circle r='3'><animate attributeName='r' values='0;10' dur='100ms' repeatCount='1.5' fill='{fill}'/></circle>"))).unwrap().player();
        for t in [149, 150, 151] {
            let wake = p.advance(t, 200., 200., &[]).unwrap();
            let r = if t == 149 {
                4.9
            } else if fill == "freeze" {
                5.
            } else {
                3.
            };
            assert!((p.rows()[0][9] - r).abs() < 0.00001);
            assert_eq!(
                wake,
                if t == 149 {
                    Wake::Continuous
                } else {
                    Wake::Idle
                }
            );
        }
    }
    let mut p=Scene::parse(&xml("<circle r='3'><animate attributeName='r' values='2;7' calcMode='discrete' dur='100ms' max='35ms'/></circle>")).unwrap().player();
    assert_eq!(p.advance(0, 200., 200., &[]), Ok(Wake::At(35)));
    assert_eq!(p.rows()[0][9], 2.);
    assert_eq!(p.advance(35, 200., 200., &[]), Ok(Wake::Idle));
    assert_eq!(p.rows()[0][9], 3.);
}
#[test]
fn minimum_holds_restart_lock() {
    let mut p=Scene::parse(&xml("<circle r='3'><animate id='x' begin='indefinite' restart='whenNotActive' attributeName='r' values='2;7' fill='freeze' dur='100ms' min='150ms'/></circle>")).unwrap().player();
    for (t, r) in [(0, 2.), (110, 7.), (149, 7.), (150, 2.)] {
        p.advance(t, 200., 200., &[event(t, "x", Change::Begin)])
            .unwrap();
        assert_eq!(p.rows()[0][9], r);
    }
}
#[test]
fn invalid_motion_and_durations() {
    for data in [
        "repeatCount='NaN'",
        "repeatCount='0.001'",
        "min='3s' max='1s'",
        "end='0s'",
        "repeatDur='0ms'",
        "calcMode='paced' keyTimes='0;1'",
    ] {
        assert!(Scene::parse(&xml(&format!("<circle r='2'><animate attributeName='r' values='1;3' dur='100ms' {data}/></circle>"))).is_err(),"{data}");
    }
    for data in ["M1 1", "M1 1L1 1", "M1 1L2 2M3 3L4 4", "M0 0L1 9000"] {
        assert!(
            Scene::parse(&xml(&format!(
                "<g><animateMotion path='{data}' dur='1s'/></g>"
            )))
            .is_err(),
            "{data}"
        );
    }
}
#[test]
fn sparse_matches_dense_across_all_drawings() {
    for file in std::fs::read_dir("art").unwrap() {
        let path = file.unwrap().path();
        if path.extension().unwrap() != "svg" {
            continue;
        }
        let s = Scene::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let (mut sparse, mut dense) = (s.player(), s.player());
        let mut wake = Wake::At(0);
        for t in 0..=2400 {
            if wake == Wake::Continuous || wake == Wake::At(t) {
                wake = sparse.advance(t, 360., 360., &[]).unwrap()
            }
            dense.advance(t, 360., 360., &[]).unwrap();
            assert_eq!(sparse.rows(), dense.rows(), "{path:?} t={t}");
        }
    }
}

#[test]
fn manual_stop_freezes_and_can_restart() {
    let mut p = Scene::parse(include_str!("../art/host-end.svg"))
        .unwrap()
        .player();
    let events = [event(100, "m", Change::Begin), event(440, "m", Change::End)];
    assert_eq!(p.advance(850, 200., 200., &events), Ok(Wake::Idle));
    assert_eq!(p.rows()[0][9], 47.);
    p.advance(1000, 200., 200., &[event(900, "m", Change::Begin)])
        .unwrap();
    assert_eq!(p.rows()[0][9], 35.);
    p.reset();
    p.advance(850, 200., 200., &[]).unwrap();
    assert_eq!(p.rows()[0][9], 24.);
}
#[test]
fn rejected_geometry_batch_and_retry() {
    let mut p = Scene::parse(include_str!("../art/host-x.svg"))
        .unwrap()
        .player();
    let update = event(1, "mark", Change::X(55.));
    for bad in [
        Change::Radius(10.),
        Change::Fill(0x1000000),
        Change::Width(-1.),
        Change::Scale(0.),
        Change::Y(f32::NAN),
    ] {
        assert!(
            p.advance(100, 200., 200., &[update, event(5, "mark", bad)])
                .is_err()
        );
    }
    p.advance(0, 200., 200., &[]).unwrap();
    assert_eq!(p.rows()[0][7], 40.);
    p.advance(
        2,
        200.,
        200.,
        &[update, event(2, "mark", Change::Width(35.))],
    )
    .unwrap();
    assert_eq!(p.rows()[0][7], 55.);
    assert_eq!(p.rows()[0][9], 35.);
}

#[test]
fn embedded_content_and_bad_neighbors() {
    let scene = Scene::parse(include_str!("../art/mono.svg")).unwrap();
    assert_eq!(scene.text(0), Some("8:42"));
    let p = scene.player();
    assert_eq!(p.rows()[0][9], 38.);
    assert_eq!(p.rows()[0][10], 2.);
    assert_eq!(p.rows()[0][16], 2.);
    let scene = Scene::parse(include_str!("../art/image-fit.svg")).unwrap();
    assert_eq!(scene.pixels(0).unwrap().len(), 24 * 16 * 4);
    for bad in [
        "<text> </text>",
        "<text font-family='url(x)'>A</text>",
        "<text style='font-size:99px;display:none'>A</text>",
        "<text style='fill:red;onload:bad'>A</text>",
        "<text><tspan>X</tspan></text>",
        "<image width='32' height='32' href='data:image/png;base64,AAAA'/>",
        "<image width='32' height='32' href='file:///not-opened'/>",
        "<image width='32' height='32' href='https://example.com/a'/>",
        "<image width='32' height='32' href='data:image/svg+xml;base64,AAAA'/>",
    ] {
        assert!(Scene::parse(&xml(bad)).is_err(), "{bad}")
    }
}

#[test]
fn definitions_are_checked_even_if_unused() {
    let check =
        |def: &str| Scene::parse(&xml(&format!("<defs>{def}</defs><circle r='10'/>"))).err();
    let pattern = |h, fill: &str| {
        check(&format!(
            "<pattern id='x' width='2' height='{h}' patternUnits='userSpaceOnUse'><circle r='2' fill='{fill}'/></pattern>"
        ))
    };
    assert!(pattern(2, "red").is_none());
    assert!(pattern(1000, "red").unwrap().contains("expected"));
    assert!(pattern(2, "url(#x)").unwrap().contains("solid"));
    assert!(check("<circle r='2' fill='url(https://example.org)'/>").is_some());
    assert!(check("<circle r='2' style='stroke-width:-3'/>").is_some());
}
#[test]
fn transforms_compose_within_budget() {
    let outer = "<g transform='scale(8)'>".repeat(5);
    let inner = "</g>".repeat(5);
    for angle in [0, 45] {
        let data = format!(
            "{outer}<g transform='scale(2)'><circle id='needle' transform='rotate({angle})' r='1'/></g>{inner}"
        );
        assert!(Scene::parse(&xml(&data)).is_err());
    }
    let nested = |open: &str, count| {
        xml(&format!(
            "{}<circle r='1'/>{}",
            open.repeat(count),
            "</g>".repeat(count)
        ))
    };
    assert!(
        Scene::parse(&nested(
            "<g transform='scale(8) scale(8) scale(8) scale(8) scale(8)'>",
            9
        ))
        .is_err()
    );
    assert!(
        Scene::parse(&nested(
            "<g><animateTransform attributeName='transform' type='scale' values='1;8' dur='1s'/>",
            6
        ))
        .is_err()
    );
    let mut p = Scene::parse(&nested("<g transform='scale(8)'>", 5))
        .unwrap()
        .player();
    p.advance(0, 8192., 8192., &[]).unwrap();
    assert!(p.rows().as_flattened().iter().all(|v| v.is_finite()));
    let mut p = Scene::parse(&xml(
        "<defs><circle id='x' r='2'/></defs><use id='copy' x='40' y='50' href='#x'/>",
    ))
    .unwrap()
    .player();
    p.advance(0, 200., 200., &[]).unwrap();
    assert_eq!(&p.rows()[1][4..6], &[40., 50.]);
    p.advance(1, 200., 200., &[event(1, "copy", Change::TranslateX(5.))])
        .unwrap();
    assert_eq!(&p.rows()[1][4..6], &[45., 50.]);
}

#[test]
fn one_ramp_many_instances() {
    let scene = Scene::parse(include_str!("../art/lanterns.svg")).unwrap();
    let mut p = scene.player();
    assert_eq!(p.rows().iter().filter(|r| r[6] == 11.).count(), 2);
    assert!(!p.rows().iter().any(|r| r[6] == 5.));
    p.advance(
        0,
        200.,
        200.,
        &[
            event(0, "base", Change::Fill(0x778899)),
            event(0, "ember", Change::FillOpacity(0.25)),
        ],
    )
    .unwrap();
    assert!(
        p.rows()
            .iter()
            .any(|r| r[6] == 12. && r[11] == 0x778899 as f32)
    );
    let lights: Vec<_> = p.rows().iter().filter(|r| r[6] == 1.).collect();
    assert_eq!(lights.len(), 6);
    assert!(
        lights
            .iter()
            .all(|v| v[11] == lights[0][11] && v[11] <= -3.)
    );
    assert_eq!(p.rows()[(-3. - lights[0][11]) as usize + 1][12], 0.25);
}

#[test]
fn label_is_literal_isolated_and_resettable() {
    let scene = Scene::parse(&xml("<text id='note' y='40'>start</text>")).unwrap();
    let mut p = scene.player();
    assert_eq!(p.set_text("note", "<夜> & ☀"), Ok(0));
    for bad in ["x\ny", "\0", "\u{2028}", &"界".repeat(129)] {
        assert!(p.set_text("note", bad).is_err())
    }
    assert_eq!(p.text(0), Some("<夜> & ☀"));
    assert_eq!(scene.player().text(0), Some("start"));
    assert_eq!(p.set_text("note", ""), Ok(0));
    assert_eq!(p.text(0), Some(""));
    p.reset();
    assert_eq!(p.text(0), Some("start"));
}

#[test]
fn ripple_and_fade_share_accepted_begins() {
    let s = include_str!("../art/ripples.svg")
        .replace("id=\"waveA\"", "id=\"waveA\" restart=\"whenNotActive\"");
    let scene = Scene::parse(&s).unwrap();
    let mut p = scene.player();
    assert_eq!(p.advance(0, 200., 200., &[]), Ok(Wake::Idle));
    let e = [
        event(1, "waveA", Change::Begin),
        event(500, "waveB", Change::Begin),
        event(700, "waveA", Change::Begin),
    ];
    p.advance(801, 200., 200., &e).unwrap();
    let waves: Vec<_> = p.rows().iter().filter(|r| r[6] == 1.).collect();
    assert_eq!(waves[0][9], 78.);
    assert_eq!(waves[0][12], 0.9);
    assert!(waves[1][9] < 78. && waves[1][12] > 0.9);
    assert_eq!(p.advance(2100, 200., 200., &[]), Ok(Wake::Idle));
    p.reset();
    assert_eq!(p.advance(100, 200., 200., &[]), Ok(Wake::Idle));
}

#[test]
fn gradient_boundaries() {
    let s = include_str!("../art/halo.svg");
    for bad in [
        s.replace("stop-opacity", "offset"),
        s.replace("stop-color=\"#fff7da\"", "stop-color=\"none\""),
        s.replace("id=\"light\"", "id=\"light\" spreadMethod=\"reflect\""),
        s.replace(".35;1;.35", ".35;2;.35"),
        s.replace("<circle", "<rect width=\"5\" height=\"5\"")
            .replace("</circle>", "</rect>"),
    ] {
        assert!(Scene::parse(&bad).is_err())
    }
}

#[test]
fn cutout_rows_are_geometry_and_never_ramps() {
    let raw = xml(
        "<defs><linearGradient id='g'><stop offset='0' stop-color='red'/><stop offset='1' stop-color='blue'/></linearGradient><clipPath id='c'><circle r='20' fill='url(#g)'><animate attributeName='r' to='40' dur='1s'/></circle></clipPath></defs><rect clip-path='url(#c)' width='50' height='50'/>",
    );
    assert!(Scene::parse(&raw).is_err());
    let mut p = Scene::parse(&raw.replace("url(#g)", "blue"))
        .unwrap()
        .player();
    p.advance(30, 200., 200., &[]).unwrap();
    let r = p.rows()[0];
    assert_eq!((r[6], r[9], r[23]), (8., 20.6, 2.));
}
#[test]
fn static_gradient_fallbacks() {
    let s = xml(
        "<defs><radialGradient id='g'><stop offset='0' stop-color='red'><animate attributeName='stop-color' to='blue' dur='2s'/></stop><stop offset='1' stop-color='black'/></radialGradient></defs><rect width='110' height='45' fill='url(#g)'/>",
    );
    assert!(Scene::parse(&s).is_err());
    let scene = Scene::parse_with(
        &s,
        Options {
            mode: LoadMode::Loose,
            color: 0,
        },
    )
    .unwrap();
    assert!(scene.pixels(0).is_some());
    assert!(
        scene
            .warnings()
            .iter()
            .any(|s| s.contains("initial gradient stop"))
    );

    let s = include_str!("../art/halo.svg")
        .replace("id=\"light\"", "id=\"light\" spreadMethod=\"reflect\"");
    let scene = Scene::parse_with(
        &s,
        Options {
            mode: LoadMode::Loose,
            color: 0,
        },
    )
    .unwrap();
    assert!(
        scene
            .warnings()
            .iter()
            .any(|s| s.contains("initial gradient stop"))
    );
    let s = xml(
        "<defs><linearGradient id='g'><stop offset='0' stop-color='red'/><stop offset='1' stop-color='blue'/></linearGradient></defs><rect fill='url(#g)' width='50' height='50' rx='4' ry='7'/>",
    );
    assert!(Scene::parse(&s).unwrap().pixels(0).is_some());
}

#[test]
fn density_limit_includes_the_last_copy() {
    let s = xml(&"<circle r='1'/>".repeat(384));
    let scene = Scene::parse(&s).unwrap();
    let mut p = scene.player();
    p.advance(0, 400., 400., &[]).unwrap();
    assert_eq!(p.rows().len(), 384);
    assert!(Scene::parse(&xml(&"<circle/>".repeat(385))).is_err());
}
#[test]
fn delayed_starts_survive_restarts_and_reset() {
    let s = Scene::parse(include_str!("../art/echo.svg")).unwrap();
    let mut p = s.player();
    let input = [
        event(0, "play", Change::Begin),
        event(160, "play", Change::Begin),
        event(220, "play", Change::Begin),
    ];
    p.advance(360, 200., 200., &input).unwrap();
    let mut q = s.player();
    for e in input {
        q.advance(e.at, 200., 200., &[e]).unwrap();
    }
    for t in [360, 409, 410, 470, 500, 660, 720, 1150, 1520] {
        assert_eq!(p.advance(t, 200., 200., &[]), q.advance(t, 200., 200., &[]));
        assert_eq!(p.rows(), q.rows());
        if t == 409 {
            assert!(p.rows()[7][9] > 22.)
        }
        if t == 410 {
            assert_eq!(p.rows()[7][9], 10.)
        }
    }
    p.reset();
    assert_eq!(p.advance(800, 200., 200., &[]), Ok(Wake::Idle));
}
#[test]
fn delayed_wake_overflow_and_retry() {
    let s=Scene::parse(&xml("<circle r='1'><set id='a' attributeName='r' to='3' dur='5ms' begin='indefinite'/><set attributeName='cx' to='19' dur='5ms' begin='a.begin+100ms'/></circle>")).unwrap();
    let mut p = s.player();
    let start = event(0, "a", Change::Begin);
    assert_eq!(p.advance(0, 200., 200., &[start; 64]), Ok(Wake::At(5)));
    assert!(
        p.advance(1, 200., 200., &[event(1, "a", Change::Begin)])
            .is_err()
    );
    assert_eq!(p.advance(5, 200., 200., &[]), Ok(Wake::At(100)));
    assert_eq!(p.advance(100, 200., 200., &[]), Ok(Wake::At(105)));
    assert_eq!(p.rows()[0][7], 19.);
    assert_eq!(p.advance(105, 200., 200., &[]), Ok(Wake::Idle));
}
#[test]
fn shared_tint_and_local_scale_are_atomic() {
    let mut p = Scene::parse(include_str!("../art/echo.svg"))
        .unwrap()
        .player();
    p.advance(
        0,
        200.,
        200.,
        &[
            event(0, "row", Change::ScaleLocal(0.5)),
            event(0, "tint", Change::Fill(0x123456)),
        ],
    )
    .unwrap();
    assert_eq!(&p.rows()[1][..6], &[0.5, 0., 0., 0.5, 100., 100.]);
    for stop in &p.rows()[3..6] {
        assert_eq!(stop[11], 0x123456 as f32)
    }
    let mut q = Scene::parse(include_str!("../art/halo.svg"))
        .unwrap()
        .player();
    assert!(
        q.advance(0, 200., 200., &[event(0, "light", Change::Fill(1))])
            .is_err()
    );
}

#[test]
fn ignored_starts_use_no_capacity_and_reset_clears_future_starts() {
    for mode in ["never", "whenNotActive"] {
        let xml = include_str!("../art/echo.svg")
            .replace("id=\"play\"", &format!("id=\"play\" restart=\"{mode}\""));
        let mut p = Scene::parse(&xml).unwrap().player();
        p.advance(0, 200., 200., &[event(0, "play", Change::Begin)])
            .unwrap();
        p.advance(1, 200., 200., &[event(1, "play", Change::Begin); 64])
            .unwrap();
        p.reset();
        assert_eq!(p.advance(0, 200., 200., &[]), Ok(Wake::Idle));
        assert_eq!(p.advance(550, 200., 200., &[]), Ok(Wake::Idle));
        assert_eq!(p.rows()[7][9], 10.);
    }
}
