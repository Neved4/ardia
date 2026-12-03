use ardia_theme::color::RgbaColor;
use ardia_theme::grain::{GrainTexture, TILE_SIDE};
use ardia_theme::json::{MAX_SAFE_INTEGER, js_number};
use ardia_theme::layout::tab_strip::{TAB_PITCH, TAB_WIDTH, tab_widths};
use ardia_theme::theme_file::{RoleValue, parse_theme_file, theme_color};
use proptest::prelude::*;
use serde_json::{Value, json};

fn color_from_json(text: &str) -> Option<RgbaColor> {
    theme_color(&Value::String(text.to_owned()))
}

fn grain_doc(value: f64) -> String {
    json!({ "dark": { "grain": value } }).to_string()
}

fn accepted_grain(value: f64) -> Option<f32> {
    let parsed = parse_theme_file("t.json", &grain_doc(value));
    let roles = parsed.roles?;
    roles
        .dark
        .iter()
        .find_map(|(name, v)| match (name.as_str(), v) {
            ("grain", RoleValue::Number(n)) => Some(*n),
            _ => None,
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn hex_triples_round_trip_through_both_parsers(r in 0u8..=255, g in 0u8..=255, b in 0u8..=255) {
        let text = format!("#{r:02x}{g:02x}{b:02x}");
        let theme = color_from_json(&text).expect("theme parser accepts #RRGGBB");
        let general = RgbaColor::parse(&text).expect("RgbaColor::parse accepts #RRGGBB");
        prop_assert_eq!(theme.to_u8(), [r, g, b, 255]);
        prop_assert_eq!(general.to_u8(), [r, g, b, 255]);
        let short = format!("#{:x}{:x}{:x}", r / 17, g / 17, b / 17);
        if r % 17 == 0 && g % 17 == 0 && b % 17 == 0 {
            prop_assert_eq!(color_from_json(&short).map(|c| c.to_u8()), Some([r, g, b, 255]));
        }
    }

    #[test]
    fn to_hex_survives_a_parse(r in 0.0f32..=1.0, g in 0.0f32..=1.0, b in 0.0f32..=1.0, a in 0.0f32..=1.0) {
        let color = RgbaColor::new(r, g, b, a).quantized();
        let back = RgbaColor::parse(&color.to_hex()).expect("to_hex output parses");
        prop_assert_eq!(back.to_u8(), color.to_u8());
    }

    #[test]
    fn contrast_ratio_is_symmetric_and_within_one_to_twenty_one(
        a in (0.0f32..=1.0, 0.0f32..=1.0, 0.0f32..=1.0),
        b in (0.0f32..=1.0, 0.0f32..=1.0, 0.0f32..=1.0),
    ) {
        let x = RgbaColor::new(a.0, a.1, a.2, 1.0);
        let y = RgbaColor::new(b.0, b.1, b.2, 1.0);
        let ratio = x.contrast_ratio(y);
        prop_assert!((1.0..=21.0 + 1e-3).contains(&ratio), "ratio {ratio}");
        prop_assert!((ratio - y.contrast_ratio(x)).abs() < 1e-5);
    }

    #[test]
    fn integral_json_numbers_are_exact_integers(v in -MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER) {
        let value = js_number(v.trunc());
        prop_assert_eq!(value.as_i64(), Some(v.trunc() as i64));
    }

    #[test]
    fn non_finite_json_numbers_become_null(choice in 0u8..3) {
        let v = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY][usize::from(choice)];
        prop_assert_eq!(js_number(v), Value::Null);
    }

    #[test]
    fn grain_lookup_wraps_with_the_tile_side(x in -5000i64..5000, y in -5000i64..5000, texture in 0usize..4) {
        let texture = GrainTexture::from_index(texture).expect("texture index");
        let tile = ardia_theme::grain::GrainTile::get(texture);
        let side = TILE_SIDE as i64;
        prop_assert_eq!(tile.alpha_at(x, y), tile.alpha_at(x + side, y));
        prop_assert_eq!(tile.alpha_at(x, y), tile.alpha_at(x, y - side));
    }

    #[test]
    fn tab_widths_stay_within_bounds(
        room in 0.0f32..4000.0,
        minimums in prop::collection::vec(0.0f32..300.0, 1..12),
    ) {
        let widths = tab_widths(room, &minimums);
        prop_assert_eq!(widths.len(), minimums.len());
        for width in &widths {
            prop_assert!(*width >= 0.0 && *width <= TAB_WIDTH + 1e-3, "width {width}");
        }
    }

    #[test]
    fn tabs_fit_the_room_when_their_minimums_do(
        room in 0.0f32..4000.0,
        minimums in prop::collection::vec(0.0f32..300.0, 1..12),
    ) {
        let count = minimums.len() as f32;
        let gaps = (TAB_PITCH - TAB_WIDTH) * (count - 1.0);
        let held: f32 = minimums.iter().map(|m| m.min(TAB_WIDTH)).sum();
        prop_assume!(held + gaps <= room);
        let widths = tab_widths(room, &minimums);
        let total: f32 = widths.iter().sum::<f32>() + gaps;
        prop_assert!(total <= room + 0.5, "total {total} exceeds room {room}");
    }

    #[test]
    fn theme_numbers_accept_only_the_documented_range(v in -2.0f64..3.0) {
        prop_assume!(!(v > 1.0 && v < 1.0 + 1e-6) && !(v < 0.0 && v > -1e-6));
        let accepted = accepted_grain(v).is_some();
        let expected = (0.0..=1.0).contains(&v);
        prop_assert_eq!(accepted, expected, "grain {}", v);
    }
}

#[test]
fn canonical_decimal_channels_only() {
    for n in 0u16..1000 {
        let canonical = n.to_string();
        for spelling in [canonical.clone(), format!("0{n}"), format!("{n:03}")] {
            let text = format!("rgb({spelling},0,0)");
            let accepted = color_from_json(&text).is_some();
            let expected = n <= 255 && spelling == canonical;
            assert_eq!(accepted, expected, "{text}");
        }
    }
}

#[test]
fn alpha_grammar_matches_the_documented_rule() {
    let accepted = ["0", "1", "0.5", ".5", "0.25", "1.0", "1.00", "0.0"];
    let rejected = [
        "1.5", "2", "-0.5", "0.", "1.", ".", "1e0", "00.5", "1.01", "",
    ];
    for text in accepted {
        assert!(
            color_from_json(&format!("rgba(1,2,3,{text})")).is_some(),
            "{text}"
        );
    }
    for text in rejected {
        assert!(
            color_from_json(&format!("rgba(1,2,3,{text})")).is_none(),
            "{text}"
        );
    }
}

#[test]
#[ignore = "counterexample: the number check casts the JSON f64 to f32 before the range test, so 1.00000001 rounds to 1.0 and is accepted for a 0..1 role. Repro: parse_theme_file on {\"dark\":{\"grain\":1.00000001}} yields Number(1.0) with no problem."]
fn grain_just_above_one_is_rejected_counterexample() {
    assert_eq!(accepted_grain(1.000_000_01), None);
}

#[test]
#[ignore = "counterexample: theme_color (theme file) and RgbaColor::parse (general) disagree. RgbaColor::parse accepts rgb(1,2,3,0.5) and #RGBA while theme_color rejects both."]
fn theme_and_general_parsers_agree_counterexample() {
    for text in ["rgb(1,2,3,0.5)", "#f00f"] {
        assert_eq!(
            color_from_json(text).is_some(),
            RgbaColor::parse(text).is_some(),
            "{text}"
        );
    }
}

#[test]
#[ignore = "counterexample: RgbaColor::parse does not range-check rgb() channels. Repro: RgbaColor::parse(\"rgb(300,0,0)\") has r = 300/255 > 1.0, so a channel escapes the 0..1 range the type documents."]
fn general_parser_channels_stay_in_unit_range_counterexample() {
    let color = RgbaColor::parse("rgb(300,0,0)").expect("accepted");
    assert!((0.0..=1.0).contains(&color.r), "r = {}", color.r);
}

#[test]
#[ignore = "counterexample: duplicate JSON keys are resolved silently (last one wins) and no problem is reported. Repro: {\"dark\":{\"card\":\"#000000\"},\"dark\":{}} gives an empty dark role list and no problems."]
fn duplicate_keys_are_reported_counterexample() {
    let parsed = parse_theme_file("t.json", r##"{"dark":{"card":"#000000"},"dark":{}}"##);
    assert!(!parsed.problems.is_empty(), "duplicate key passed silently");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(3000))]

    #[test]
    fn parse_theme_file_never_panics_and_only_objects_yield_roles(text in ".{0,200}") {
        let parsed = parse_theme_file("t.json", &text);
        let is_object = serde_json::from_str::<Value>(&text)
            .map(|v| v.is_object())
            .unwrap_or(false);
        prop_assert_eq!(parsed.roles.is_some(), is_object);
    }
}
