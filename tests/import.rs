// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
use smile::*;
fn svg(body: &str) -> String {
    format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 200 200'>{body}</svg>")
}
const LOOSE: Options = Options {
    mode: LoadMode::Loose,
    color: 0x112233,
};
#[test]
fn loose_reports_losses_and_preserves_good_siblings() {
    let xml = svg(
        "<title>Icon &amp; clock</title><desc>日</desc><defs><filter id='f'><feMerge/></filter></defs><style>.x{fill:red}</style><circle r='20' fill='currentColor' class='x' filter='url(#f)'><animate attributeName='r' to='50' dur='1s'/><animate attributeName='cy' begin='click' dur='1s' to='1'/></circle>",
    );
    assert!(Scene::parse(&xml).is_err());
    let s = Scene::parse_with(&xml, LOOSE).unwrap();
    assert_eq!(s.title(), "Icon & clock");
    assert_eq!(s.description(), "日");
    assert_eq!(s.warnings().len(), 5, "{:?}", s.warnings());
    let mut p = s.player();
    p.advance(500, 200., 200., &[]).unwrap();
    assert_eq!(p.rows()[0][9], 35.);
    assert_eq!(p.rows()[0][11], LOOSE.color as f32);
    assert!(
        Scene::parse_with(
            &xml,
            Options {
                color: 0x1000000,
                ..LOOSE
            }
        )
        .is_err()
    );
}
#[test]
fn no_unmasking() {
    for (key, resource) in [("mask", "mask"), ("clip-path", "clipPath")] {
        let xml = svg(&format!(
            "<defs><{resource} id='m'><other/></{resource}></defs><rect {key}='url(#m)' width='100' height='100'/><circle r='20'/>"
        ));
        let s = Scene::parse_with(&xml, LOOSE).unwrap();
        assert_eq!(s.cost().0, 1);
        assert_eq!(s.player().rows()[0][6], 1.);
        assert_eq!(s.warnings().len(), 2);
    }
}
#[test]
fn both_modes_enforce_safety_before_dropping_content() {
    for b in [
        "<unknown><script/></unknown>",
        "<unknown><image href='http://example.com'/></unknown>",
        "<unknown><path onload='x'/></unknown>",
        "<unknown><g id='a'/><g id='a'/></unknown>",
        "<unknown><circle r='NaN'/></unknown>",
        "<image width='1' height='2' href='data:image/png;base64,AAAA'/>",
        "<g><path fill='url(file:///tmp/a)'/></g>",
        "<unknown>",
        "<g transform='scale(9)'/>",
        &"<other/>".repeat(65),
        &"<circle/>".repeat(256),
    ] {
        for opts in [LOOSE, Options::default()] {
            assert!(
                Scene::parse_with(&svg(&format!("<circle r='2'/>{b}")), opts).is_err(),
                "{b}"
            );
        }
    }
    assert!(Scene::parse_with(&svg("<unknown/>"), LOOSE).is_err());
    assert!(
        Scene::parse_with(&format!("<!DOCTYPE svg>{}", svg("<circle r='5'/>")), LOOSE).is_err()
    );
}
#[test]
fn to_base_inherits_and_restarts() {
    let s=Scene::parse(&svg("<g stroke-width='6'><circle id='q' r='3'><animate attributeName='stroke-width' id='go' begin='indefinite' dur='100ms' to='12'/></circle></g>")).unwrap();
    let mut p = s.player();
    let go = |at| Input {
        at,
        id: "go",
        change: Change::Begin,
    };
    p.advance(70, 200., 200., &[go(20)]).unwrap();
    assert_eq!(p.rows()[1][15], 9.);
    p.advance(90, 200., 200., &[go(90)]).unwrap();
    assert_eq!(p.rows()[1][15], 6.);
    p.reset();
    assert_eq!(p.advance(70, 200., 200., &[]), Ok(Wake::Idle));
    assert!(
        p.advance(
            75,
            200.,
            200.,
            &[Input {
                at: 71,
                id: "q",
                change: Change::StrokeWidth(3.)
            }]
        )
        .is_err()
    );
}
#[test]
fn durationless_set_sleeps_and_ends() {
    let mut p = Scene::parse(&svg(
        "<circle r='4'><set attributeName='r' to='9' begin='.3' end='1'/></circle>",
    ))
    .unwrap()
    .player();
    for (t, w, r) in [
        (0, Wake::At(300), 4.),
        (300, Wake::At(1000), 9.),
        (1000, Wake::Idle, 4.),
    ] {
        assert_eq!(p.advance(t, 200., 200., &[]), Ok(w));
        assert_eq!(p.rows()[0][9], r);
    }
    let mut p = Scene::parse(include_str!("../art/hold.svg"))
        .unwrap()
        .player();
    assert_eq!(p.advance(MAX_TIME, 200., 200., &[]), Ok(Wake::Idle));
    assert_eq!(p.rows()[0][11], 0xfc5469 as f32);
}
#[test]
fn morph_buffers_are_independent_and_atomic() {
    let s = Scene::parse(include_str!("../art/morph.svg")).unwrap();
    let mut a = s.player();
    let b = s.player();
    let before = s.path(0).unwrap().to_vec();
    a.advance(1000, 200., 200., &[]).unwrap();
    assert_eq!(a.path(0).unwrap()[5], -120.);
    assert_eq!(b.path(0).unwrap(), before);
    assert!(
        a.advance(
            1900,
            200.,
            200.,
            &[Input {
                at: 1200,
                id: "unknown",
                change: Change::Fill(0)
            }]
        )
        .is_err()
    );
    assert_eq!(a.path(0).unwrap()[5], -120.);
    a.reset();
    assert_eq!(a.path(0).unwrap(), before);
    a.advance(2001500, 200., 200., &[]).unwrap();
    assert_eq!(a.path(0).unwrap()[5], -20.);
}
#[test]
fn linked_clock_boundaries() {
    let mut p = Scene::parse(include_str!("../art/linked.svg"))
        .unwrap()
        .player();
    for (t, w, a, b) in [
        (200, Wake::Continuous, 42., 22.),
        (400, Wake::Continuous, 22., 22.),
        (600, Wake::Continuous, 22., 42.),
        (800, Wake::At(1000), 22., 22.),
        (6000000200, Wake::Continuous, 42., 22.),
    ] {
        assert_eq!(p.advance(t, 200., 200., &[]), Ok(w));
        assert_eq!((p.rows()[0][9], p.rows()[1][9]), (a, b));
    }
}
#[test]
fn strict_rejects_ambiguous_inputs() {
    for b in [
        "<circle><animate id='a' begin='a.end' attributeName='r' dur='1s' to='2'/></circle>",
        "<circle><animate id='a' begin='0;a.begin' attributeName='r' dur='1s' to='2'/></circle>",
        "<circle><animate begin='n.end' attributeName='r' dur='1s' to='2'/></circle>",
        "<circle><animateMotion dur='1s'><mpath href='#none'/></animateMotion></circle>",
        "<path id='r' d='M0 0L2 2'><animateMotion dur='1s'><mpath href='#r'/></animateMotion></path>",
        "<path d='M0 0L2 2'><animate attributeName='d' to='M1 2Q1 2 3 4' dur='1s'/></path>",
        "<defs><linearGradient id='g' gradientTransform='scale(0)'><stop offset='0' stop-color='blue'/></linearGradient></defs>",
        "<defs><filter id='f'><feOffset in='future'/></filter></defs>",
        "<circle stroke-dasharray='0 0'/>",
        "<circle r='1'><set attributeName='r' to='2'/><set attributeName='r' to='4'/></circle>",
    ] {
        assert!(
            Scene::parse(&svg(&format!("{b}<circle r='12'/>"))).is_err(),
            "{b}"
        )
    }
}

#[test]
fn legacy_link_is_still_local() {
    let s = svg(
        "<path id='route' d='M0 0L100 0'/><circle r='3'><animateMotion dur='1s'><mpath xmlns:xlink='http://www.w3.org/1999/xlink' xlink:href='#route'/></animateMotion></circle>",
    );
    let mut p = Scene::parse(&s).unwrap().player();
    p.advance(500, 200., 200., &[]).unwrap();
    assert_eq!(p.rows()[1][4], 50.);
    assert!(Scene::parse_with(&s.replace("#route", "file:///somewhere"), LOOSE).is_err());
}
#[test]
fn loose_matches_strict_for_every_fixture() {
    for entry in std::fs::read_dir("art").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().unwrap() != "svg" {
            continue;
        }
        let xml = std::fs::read_to_string(&path).unwrap();
        let loose = Scene::parse_with(
            &xml,
            Options {
                mode: LoadMode::Loose,
                ..Options::default()
            },
        )
        .unwrap();
        assert!(loose.warnings().is_empty(), "{path:?}");
        let mut a = Scene::parse(&xml).unwrap().player();
        let mut b = loose.player();
        for ms in [0, 457, 2451] {
            assert_eq!(
                a.advance(ms, 360., 360., &[]),
                b.advance(ms, 360., 360., &[])
            );
            assert_eq!(a.rows(), b.rows(), "{path:?}");
            for i in 0..a.rows().len() {
                assert_eq!(a.path(i), b.path(i))
            }
        }
    }
}
#[test]
fn loose_never_unclips_css_or_text() {
    let defs = "<defs><mask id='m'><unknown/></mask><clipPath id='c'><rect width='20' height='20'><animate attributeName='width' dur='1s' to='5'/></rect></clipPath></defs>";
    for target in [
        "<rect style='mask:url(#m)' width='90' height='90'/>",
        "<rect style='Mask:url(#m)' width='90' height='90'/>",
        "<rect style='CLIP-PATH:url(#m)' width='90' height='90'/>",
        "<text clip-path='url(#c)'>Mixed <tspan>runs</tspan></text>",
    ] {
        let doc = svg(&format!("{defs}{target}<circle r='15'/>"));
        let result = Scene::parse_with(&doc, LOOSE).unwrap();
        assert_eq!(result.cost().0, 1);
    }
    let cached = svg(
        "<defs><clipPath id='c'><rect width='20' height='20'><animate attributeName='width' dur='1s' to='5'/></rect></clipPath></defs><g style='isolation:isolate'><rect clip-path='url(#c)' width='40' height='40'/></g>",
    );
    assert!(Scene::parse(&cached).is_err());
    assert!(
        Scene::parse_with(
            &svg("<circle r='2'/>").replace("<svg ", "<svg mask='url(#missing)' "),
            LOOSE
        )
        .is_err()
    );
}
#[test]
fn invalid_link_only_removes_dependents() {
    let s=Scene::parse_with(&svg("<circle r='5'><animate id='a' attributeName='r' dur='1s' to='10'/><animate attributeName='cx' begin='a.end' to='10' dur='1s'/><animate id='b' attributeName='cy' begin='missing.end' to='9' dur='1s'/><animate href='#wrong' attributeName='fill' to='red' dur='5s'/></circle><circle r='2'><animate attributeName='r' begin='b.end' dur='1s' to='7'/></circle>"),LOOSE).unwrap();
    assert_eq!(s.warnings().len(), 3);
    let mut p = s.player();
    p.advance(1500, 200., 200., &[]).unwrap();
    assert_eq!(p.rows()[0][7], 5.);
    assert_eq!(p.rows()[0][11], 0.);
}
#[test]
fn hard_preflight_and_bounded_color() {
    let many = "1;".repeat(65);
    for bad in [
        "<style>@import 'https://example.org'</style>",
        "<unknown><image href='data:image/png;base64,AAAA'/></unknown>",
        "<animate to='1e999'/>",
        "<animate to='+Infinity'/>",
        &format!("<animate values='{many}'/>"),
    ] {
        assert!(
            Scene::parse_with(&svg(&format!("<circle r='3'/>{bad}")), LOOSE).is_err(),
            "{bad}"
        );
    }
    let doc = svg(&format!(
        "<g color='red{}'>{}</g>",
        " ".repeat(4096),
        "<circle r='2' fill='currentColor'/>".repeat(70)
    ));
    assert_eq!(Scene::parse(&doc).unwrap().cost().0, 71);
}
#[test]
fn fallback_paints() {
    let doc = svg(
        "<defs><filter id='f'><feOffset in='BackgroundImage'/></filter></defs><circle r='3' filter='url(#f)'/><circle r='2' fill='rgba(0,0,0,0.5)'/><rect width='2' height='2' style='mix-blend-mode:hard-light'/>",
    );
    let s = Scene::parse_with(&doc, LOOSE).unwrap();
    assert_eq!(s.cost().0, 3);
    assert!(s.warnings().len() >= 4);
}
#[test]
fn coverage_and_motion_limits_are_never_relaxed() {
    for attr in [
        "display='none'",
        "style='display:none'",
        "fill='rgba(1,2,3,0)'",
    ] {
        let doc = svg(&format!(
            "<defs><mask id='m' mask-type='alpha'><rect width='30' height='30' {attr}/></mask></defs><rect width='24' height='24' mask='url(#m)'/><circle r='5'/>"
        ));
        let s = Scene::parse_with(&doc, LOOSE).unwrap();
        assert_eq!(s.cost().0, 1);
        assert_eq!(s.player().rows()[0][6], 1.);
    }
    let curve = "C0 7000 7000 7000 7000 0C7000 7000 0 7000 0 0".repeat(3);
    for bad in [
        "<animate attributeName='r' to='9000' dur='1s'/>",
        &format!("<animateMotion path='M0 0{curve}' dur='1s'/>"),
    ] {
        assert!(Scene::parse_with(&svg(&format!("<circle r='1'>{bad}</circle>")), LOOSE).is_err());
    }
    let doc = svg("<circle r='4' style='mix-blend-mode:multiply'/><circle r='9'/>");
    assert_eq!(Scene::parse_with(&doc, LOOSE).unwrap().cost().0, 2);
}
