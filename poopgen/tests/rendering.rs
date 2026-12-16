use poopgen::{Accessory, Attributes, Error, EyeShape, MouthShape, RenderOptions, Rgb, render_svg};
use proptest::prelude::*;
use roxmltree::{Document, Node};
use rstest::rstest;
use serde_json::json;

fn render(attributes: &Attributes) -> String {
    render_svg(attributes, &RenderOptions::default()).unwrap()
}

fn nodes<'a, 'input>(
    doc: &'a Document<'input>,
    class: &'a str,
) -> impl Iterator<Item = Node<'a, 'input>> + 'a {
    doc.descendants()
        .filter(move |node| node.attribute("class") == Some(class))
}

fn tree(svg: &str) -> usvg::Tree {
    usvg::Tree::from_str(svg, &usvg::Options::default()).unwrap()
}

fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 0.02, "expected {b}, got {a}");
}

/// Add IDs to elements in a test copy so the SVG parser can locate their true geometry.
fn bounds(svg: &str, class: &str, index: usize) -> usvg::Rect {
    let doc = Document::parse(svg).unwrap();
    let node = nodes(&doc, class).nth(index).unwrap();
    let opening = node.range().start + 1 + node.tag_name().name().len();
    let mut tagged = svg.to_owned();
    tagged.insert_str(opening, r#" id="measure""#);
    tree(&tagged)
        .node_by_id("measure")
        .unwrap()
        .abs_stroke_bounding_box()
}

#[test]
fn default_is_a_standalone_transparent_svg_with_a_face() {
    let svg = render(&Attributes::default());
    let doc = Document::parse(&svg).unwrap();
    assert!(
        doc.root_element()
            .has_tag_name(("http://www.w3.org/2000/svg", "svg"))
    );
    assert_eq!(doc.root_element().attribute("viewBox"), Some("0 0 400 400"));
    assert_eq!(nodes(&doc, "body").count(), 1);
    assert_eq!(nodes(&doc, "eye").count(), 2);
    assert_eq!(nodes(&doc, "pupil").count(), 2);
    assert_eq!(nodes(&doc, "mouth").count(), 1);
    assert_eq!(nodes(&doc, "background").count(), 0);
    assert!(!doc.descendants().any(|node| node.attribute("id").is_some()));
    let tree = tree(&svg);
    near(tree.size().width(), 400.0);
    assert!(tree.root().abs_stroke_bounding_box().width() > 200.0);
}

#[rstest]
#[case(EyeShape::Normal, "ellipse", true)]
#[case(EyeShape::Happy, "path", false)]
#[case(EyeShape::Sleepy, "path", true)]
#[case(EyeShape::Angry, "path", true)]
#[case(EyeShape::Surprised, "ellipse", true)]
#[case(EyeShape::Closed, "path", false)]
#[case(EyeShape::Crossed, "ellipse", true)]
fn eye_shapes(#[case] eye_shape: EyeShape, #[case] element: &str, #[case] visible_pupils: bool) {
    let attributes = Attributes {
        eye_shape,
        ..Attributes::default()
    };
    let svg = render(&attributes);
    let doc = Document::parse(&svg).unwrap();
    let eye = nodes(&doc, "eye").next().unwrap();
    assert!(eye.first_element_child().unwrap().has_tag_name(element));
    assert_eq!(
        nodes(&doc, "pupil").count(),
        if visible_pupils { 2 } else { 0 }
    );
    let large_pupils = render(&Attributes {
        pupil_size: 150,
        ..attributes
    });
    assert_eq!(large_pupils != svg, visible_pupils);
    assert!(bounds(&svg, "eye", 0).height() > 0.0);
}

#[rstest]
#[case(MouthShape::Smile, 2)]
#[case(MouthShape::Grin, 2)]
#[case(MouthShape::Neutral, 1)]
#[case(MouthShape::Frown, 1)]
#[case(MouthShape::Surprised, 2)]
#[case(MouthShape::Smirk, 1)]
#[case(MouthShape::TongueOut, 3)]
fn mouth_shapes(#[case] mouth_shape: MouthShape, #[case] paths: usize) {
    let svg = render(&Attributes {
        mouth_shape,
        ..Attributes::default()
    });
    let doc = Document::parse(&svg).unwrap();
    let mouth = nodes(&doc, "mouth").next().unwrap();
    assert_eq!(
        mouth.children().filter(|n| n.has_tag_name("path")).count(),
        paths
    );
    assert!(bounds(&svg, "mouth", 0).height() > 0.0);
}

#[rstest]
#[case(Accessory::Glasses, "glasses")]
#[case(Accessory::Sunglasses, "sunglasses")]
#[case(Accessory::TopHat, "top-hat")]
#[case(Accessory::Crown, "crown")]
#[case(Accessory::BowTie, "bow-tie")]
#[case(Accessory::Mustache, "mustache")]
#[case(Accessory::Halo, "halo")]
#[case(Accessory::Horns, "horns")]
#[case(Accessory::ClockNecklace, "clock-necklace")]
fn individual_accessories(#[case] accessory: Accessory, #[case] class: &str) {
    let svg = render(&Attributes {
        accessories: vec![accessory],
        ..Attributes::default()
    });
    assert_eq!(nodes(&Document::parse(&svg).unwrap(), class).count(), 1);
    assert!(bounds(&svg, class, 0).width() > 30.0);
}

#[rstest]
#[case(Accessory::Glasses, Accessory::Sunglasses)]
#[case(Accessory::Sunglasses, Accessory::Glasses)]
#[case(Accessory::Horns, Accessory::Halo)]
#[case(Accessory::Crown, Accessory::TopHat)]
#[case(Accessory::BowTie, Accessory::ClockNecklace)]
#[case(Accessory::ClockNecklace, Accessory::BowTie)]
#[case(Accessory::Mustache, Accessory::Mustache)]
fn first_accessory_in_a_conflicting_group_wins(
    #[case] first: Accessory,
    #[case] second: Accessory,
) {
    let duplicate = Attributes {
        accessories: vec![first, first, second],
        ..Attributes::default()
    };
    assert_eq!(duplicate.validate(), Ok(()));
    assert_eq!(
        render(&duplicate),
        render(&Attributes {
            accessories: vec![first],
            ..Attributes::default()
        })
    );
}

#[test]
fn accessories_follow_paint_order_independent_of_compatible_input_order() {
    let forward = vec![
        Accessory::Horns,
        Accessory::Glasses,
        Accessory::Mustache,
        Accessory::ClockNecklace,
    ];
    let backward = forward.iter().copied().rev().collect();
    let svg = render(&Attributes {
        accessories: forward,
        ..Attributes::default()
    });
    assert_eq!(
        svg,
        render(&Attributes {
            accessories: backward,
            ..Attributes::default()
        })
    );
    let doc = Document::parse(&svg).unwrap();
    let classes: Vec<_> = doc
        .root_element()
        .first_element_child()
        .unwrap()
        .children()
        .filter_map(|node| node.attribute("class"))
        .collect();
    assert_eq!(
        classes,
        [
            "horns",
            "body",
            "eye",
            "eye",
            "mouth",
            "glasses",
            "mustache",
            "clock-necklace"
        ]
    );
}

#[rstest]
#[case(2)]
#[case(3)]
#[case(4)]
#[case(5)]
fn body_has_one_base_fill_and_optional_layer_lines(
    #[case] layers: u8,
    #[values(false, true)] layer_lines: bool,
) {
    let svg = render(&Attributes {
        layers,
        layer_lines,
        hue: 205,
        saturation: 80,
        lightness: 70,
        ..Attributes::default()
    });
    let doc = Document::parse(&svg).unwrap();
    let body = nodes(&doc, "body").next().unwrap();
    let fills: Vec<_> = body
        .children()
        .filter(|n| n.has_tag_name("path") && n.attribute("opacity").is_none())
        .filter_map(|n| n.attribute("fill"))
        .filter(|fill| *fill != "none")
        .collect();
    assert_eq!(fills, ["hsl(205, 80%, 67%)"]);
    assert_eq!(
        nodes(&doc, "layer-line").count(),
        if layer_lines {
            usize::from(layers - 1)
        } else {
            0
        }
    );
    assert!(
        nodes(&doc, "layer-line").all(|line| line.attribute("fill") == Some("none")
            && line.attribute("stroke").unwrap().starts_with("hsl("))
    );
}

#[test]
fn options_serialize_and_the_background_fills_only_the_independent_canvas() {
    let attributes = Attributes {
        tilt: 23,
        ..Attributes::default()
    };
    let options = RenderOptions {
        background: Some(Rgb {
            r: 5,
            g: 34,
            b: 200,
        }),
    };
    let data = json!({"background": {"r": 5, "g": 34, "b": 200}});
    assert_eq!(serde_json::to_value(options).unwrap(), data);
    assert_eq!(
        serde_json::from_value::<RenderOptions>(data).unwrap(),
        options
    );
    assert_eq!(
        serde_json::from_str::<RenderOptions>("{}").unwrap(),
        RenderOptions::default()
    );
    let svg = render_svg(&attributes, &options).unwrap();
    let doc = Document::parse(&svg).unwrap();
    let background = nodes(&doc, "background").next().unwrap();
    assert_eq!(background.parent(), Some(doc.root_element()));
    assert_eq!(background.attribute("fill"), Some("#0522c8"));
    let painted = bounds(&svg, "background", 0);
    assert_eq!(
        (
            painted.left(),
            painted.top(),
            painted.right(),
            painted.bottom()
        ),
        (0.0, 0.0, 400.0, 400.0)
    );
    let transparent = render(&attributes);
    let poop = doc.root_element().last_element_child().unwrap();
    let other_doc = Document::parse(&transparent).unwrap();
    let other_poop = other_doc.root_element().last_element_child().unwrap();
    assert_eq!(&svg[poop.range()], &transparent[other_poop.range()]);
}

#[rstest]
#[case::width("width", 60, 140)]
#[case::height("height", 60, 140)]
#[case::layers("layers", 2, 5)]
#[case::tilt("tilt", -30, 30)]
#[case::hue("hue", 0, 359)]
#[case::saturation("saturation", 0, 100)]
#[case::lightness("lightness", 0, 100)]
#[case::eye_width("eye_width", 50, 150)]
#[case::eye_height("eye_height", 50, 150)]
#[case::eye_spacing("eye_spacing", 60, 140)]
#[case::pupil_size("pupil_size", 50, 150)]
#[case::mouth_width("mouth_width", 50, 150)]
#[case::mouth_height("mouth_height", 50, 150)]
fn numeric_bounds_change_the_rendered_image(
    #[case] field: &str,
    #[case] min: i32,
    #[case] max: i32,
) {
    let render_value = |value| {
        let attributes = serde_json::from_value(json!({field: value})).unwrap();
        let svg = render(&attributes);
        assert!(tree(&svg).root().abs_stroke_bounding_box().width() > 0.0);
        svg
    };
    assert_ne!(render_value(min), render_value(max));
}

#[test]
fn body_and_face_follow_proportions() {
    let default = render(&Attributes::default());
    let scaled = render(&Attributes {
        width: 140,
        height: 60,
        ..Attributes::default()
    });
    for class in ["body", "eye", "mouth"] {
        let before = bounds(&default, class, 0);
        let after = bounds(&scaled, class, 0);
        near(after.width(), before.width() * 1.4);
        near(after.height(), before.height() * 0.6);
        near(after.x() - 200.0, (before.x() - 200.0) * 1.4);
        near(after.y() - 200.0, (before.y() - 200.0) * 0.6);
    }
}

#[test]
fn spacing_pupil_size_and_mouth_dimensions_change_independently() {
    let tall = render(&Attributes {
        eye_spacing: 60,
        pupil_size: 50,
        mouth_height: 150,
        ..Attributes::default()
    });
    let wide = render(&Attributes {
        eye_spacing: 140,
        pupil_size: 150,
        mouth_width: 150,
        ..Attributes::default()
    });
    let separation = |svg| bounds(svg, "eye", 1).x() - bounds(svg, "eye", 0).x();
    near(separation(&wide) / separation(&tall), 140.0 / 60.0);
    near(
        bounds(&wide, "pupil", 0).width() / bounds(&tall, "pupil", 0).width(),
        3.0,
    );
    near(
        bounds(&tall, "mouth", 0).height() / bounds(&wide, "mouth", 0).height(),
        1.5,
    );
    near(
        bounds(&wide, "mouth", 0).width() / bounds(&tall, "mouth", 0).width(),
        1.5,
    );
}

#[test]
fn accessories_follow_their_anchors_and_tilt() {
    let attributes = Attributes {
        width: 60,
        height: 140,
        eye_spacing: 140,
        eye_height: 150,
        accessories: vec![
            Accessory::Glasses,
            Accessory::Halo,
            Accessory::ClockNecklace,
        ],
        ..Attributes::default()
    };
    let svg = render(&attributes);
    let glasses = bounds(&svg, "glasses", 0);
    let left_eye = bounds(&svg, "eye", 0);
    assert!(glasses.left() < left_eye.left() && glasses.top() < left_eye.top());
    assert!(bounds(&svg, "halo", 0).bottom() < bounds(&svg, "body", 0).top());
    let face = bounds(&svg, "clock-face", 0);
    near(face.width(), face.height());
    assert!(face.bottom() > bounds(&svg, "body", 0).bottom());
    let tilt = render(&Attributes {
        tilt: 30,
        ..attributes
    });
    let angled_face = bounds(&tilt, "clock-face", 0);
    let face_y = face.top() + face.height() / 2.0;
    near(
        angled_face.left() + angled_face.width() / 2.0,
        200.0 - (face_y - 200.0) / 2.0,
    );
    let tilted_eye = bounds(&tilt, "eye", 0);
    assert!(tilted_eye.top() < left_eye.top());
    assert!(bounds(&tilt, "halo", 0).left() > bounds(&svg, "halo", 0).left());
}

#[rstest]
#[case::oversized_flat(140, 60, 30, 2, 150, 60, Accessory::Horns)]
#[case::narrow_tall(60, 140, -30, 5, 50, 140, Accessory::Crown)]
#[case::largest_left(140, 140, -30, 5, 150, 140, Accessory::TopHat)]
#[case::largest_right(140, 140, 30, 2, 150, 140, Accessory::Halo)]
#[case::largest_upright(140, 140, 0, 3, 150, 140, Accessory::TopHat)]
fn extreme_combinations_fit(
    #[case] width: u8,
    #[case] height: u8,
    #[case] tilt: i8,
    #[case] layers: u8,
    #[case] eye_width: u8,
    #[case] eye_spacing: u8,
    #[case] hat: Accessory,
) {
    let svg = render(&Attributes {
        width,
        height,
        tilt,
        layers,
        eye_spacing,
        eye_width,
        eye_height: 150,
        pupil_size: 150,
        eye_shape: EyeShape::Crossed,
        mouth_width: 150,
        mouth_height: 150,
        mouth_shape: MouthShape::TongueOut,
        layer_lines: true,
        accessories: vec![
            hat,
            Accessory::Glasses,
            Accessory::Mustache,
            Accessory::ClockNecklace,
        ],
        ..Attributes::default()
    });
    let bbox = tree(&svg).root().abs_stroke_bounding_box();
    assert!(fits(bbox), "{bbox:?}");
}

fn fits(bbox: usvg::Rect) -> bool {
    bbox.left() >= 4.0
        && bbox.top() >= 4.0
        && bbox.right() <= 396.0
        && bbox.bottom() <= 396.0
        && bbox.width() > 0.0
        && bbox.height() > 0.0
}

prop_compose! {
    fn valid_attributes()(
        body in (60_u8..=140, 60_u8..=140, 2_u8..=5, any::<bool>(), -30_i8..=30),
        color in (0_u16..=359, 0_u8..=100, 0_u8..=100),
        eyes in (
            prop::sample::select(&[EyeShape::Normal, EyeShape::Happy, EyeShape::Sleepy, EyeShape::Angry, EyeShape::Surprised, EyeShape::Closed, EyeShape::Crossed][..]),
            50_u8..=150, 50_u8..=150, 60_u8..=140, 50_u8..=150,
        ),
        mouth in (
            prop::sample::select(&[MouthShape::Smile, MouthShape::Grin, MouthShape::Neutral, MouthShape::Frown, MouthShape::Surprised, MouthShape::Smirk, MouthShape::TongueOut][..]),
            50_u8..=150, 50_u8..=150,
        ),
        accessories in prop::collection::vec(prop::sample::select(&[
            Accessory::Glasses, Accessory::Sunglasses, Accessory::TopHat, Accessory::Crown, Accessory::BowTie,
            Accessory::Mustache, Accessory::Halo, Accessory::Horns, Accessory::ClockNecklace,
        ][..]), 0..=7),
    ) -> Attributes {
        let (width, height, layers, layer_lines, tilt) = body;
        let (hue, saturation, lightness) = color;
        let (eye_shape, eye_width, eye_height, eye_spacing, pupil_size) = eyes;
        let (mouth_shape, mouth_width, mouth_height) = mouth;
        Attributes { width, height, layers, layer_lines, tilt, hue, saturation, lightness,
            eye_shape, eye_width, eye_height, eye_spacing, pupil_size, mouth_shape, mouth_width, mouth_height, accessories }
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 128,
        rng_seed: proptest::test_runner::RngSeed::Fixed(76457),
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn valid_inputs_produce_deterministic_svg_with_finite_geometry(
        attributes in valid_attributes(),
        color in prop::option::of(any::<[u8; 3]>()),
    ) {
        let original = attributes.clone();
        let options = RenderOptions { background: color.map(|[r, g, b]| Rgb { r, g, b }) };
        let svg = render_svg(&attributes, &options).unwrap();
        prop_assert_eq!(&svg, &render_svg(&attributes, &options).unwrap());
        prop_assert_eq!(&attributes, &original);
        let doc = Document::parse(&svg).unwrap();
        prop_assert_eq!(nodes(&doc, "background").count(), usize::from(color.is_some()));
        let clear = render(&attributes);
        prop_assert!(fits(tree(&clear).root().abs_stroke_bounding_box()));
        let left = bounds(&clear, "eye", 0);
        let right = bounds(&clear, "eye", 1);
        let mouth = bounds(&clear, "mouth", 0);
        let body = bounds(&clear, "body", 0);
        for feature in [left, right, mouth] {
            prop_assert!(feature.left() > body.left() && feature.right() < body.right());
            prop_assert!(feature.top() > body.top() && feature.bottom() < body.bottom());
        }
        // Compare feature extents in body coordinates, where their relative positions
        // are independent of rotation.
        let upright = render(&Attributes { tilt: 0, ..attributes });
        let left = bounds(&upright, "eye", 0);
        let right = bounds(&upright, "eye", 1);
        let mouth = bounds(&upright, "mouth", 0);
        prop_assert!(left.right() < right.left(), "eye overlap: {left:?}, {right:?}");
        prop_assert!(left.bottom().max(right.bottom()) < mouth.top());
    }

    #[test]
    fn invalid_inputs_return_the_same_typed_error_from_rendering(
        attributes in valid_attributes(),
        field in prop::sample::select(&[
            ("width", 60, 140, 255), ("height", 60, 140, 255), ("layers", 2, 5, 255),
            ("tilt", -30, 30, 127), ("hue", 0, 359, 65535), ("saturation", 0, 100, 255),
            ("lightness", 0, 100, 255), ("eye_width", 50, 150, 255), ("eye_height", 50, 150, 255),
            ("eye_spacing", 60, 140, 255), ("pupil_size", 50, 150, 255), ("mouth_width", 50, 150, 255),
            ("mouth_height", 50, 150, 255),
        ][..]),
        fraction in 0..=100,
    ) {
        let (attribute, min, max, limit) = field;
        let value = max + 1 + fraction * (limit - max - 1) / 100;
        let mut data = serde_json::to_value(attributes).unwrap();
        data[attribute] = json!(value);
        let invalid: Attributes = serde_json::from_value(data).unwrap();
        let result = render_svg(&invalid, &RenderOptions::default());
        let expected = Err(Error::OutOfRange { attribute, value, min, max });
        prop_assert_eq!(result, expected);
    }
}
