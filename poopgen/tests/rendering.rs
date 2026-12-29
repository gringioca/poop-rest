use poopgen::{Accessory, EyeShape, MouthShape, Poop, Rgb, limits};
use proptest::prelude::*;
use roxmltree::{Document, Node};
use rstest::rstest;

fn nodes<'a, 'input>(
    doc: &'a Document<'input>,
    class: &'a str,
) -> impl Iterator<Item = Node<'a, 'input>> + 'a {
    doc.descendants()
        .filter(move |node| node.attribute("class") == Some(class))
}

fn tree(svg: &str) -> usvg::Tree {
    usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default()).unwrap()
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
        .expect("measured element should have a stroke bounding box")
}

#[test]
fn default_is_a_standalone_transparent_svg_with_a_face() {
    let svg = Poop::new().to_svg();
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
    let bbox = tree
        .root()
        .abs_stroke_bounding_box()
        .expect("SVG root should have a stroke bounding box");
    assert!(bbox.width() > 200.0);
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
    let poop = Poop::new().with_eye_shape(eye_shape);
    let svg = poop.to_svg();
    let doc = Document::parse(&svg).unwrap();
    let eye = nodes(&doc, "eye").next().unwrap();
    assert!(eye.first_element_child().unwrap().has_tag_name(element));
    assert_eq!(
        nodes(&doc, "pupil").count(),
        if visible_pupils { 2 } else { 0 }
    );
    let large_pupils = poop.with_pupil_size(150).to_svg();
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
    let svg = Poop::new().with_mouth_shape(mouth_shape).to_svg();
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
    let svg = Poop::new().with_accessory(accessory).to_svg();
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
    let duplicate = Poop::new().with_accessories(vec![first, first, second]);
    assert_eq!(
        duplicate.to_svg(),
        Poop::new().with_accessory(first).to_svg()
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
    let svg = Poop::new().with_accessories(forward).to_svg();
    assert_eq!(svg, Poop::new().with_accessories(backward).to_svg());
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
    let svg = Poop::new()
        .with_layers(layers)
        .with_layer_lines(layer_lines)
        .with_hue(205)
        .with_saturation(80)
        .with_lightness(70)
        .to_svg();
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
fn background_fills_only_the_independent_canvas() {
    let poop = Poop::new().with_tilt(23).with_background(Rgb {
        r: 5,
        g: 34,
        b: 200,
    });
    let svg = poop.to_svg();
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
    let transparent = poop.without_background().to_svg();
    let poop = doc.root_element().last_element_child().unwrap();
    let other_doc = Document::parse(&transparent).unwrap();
    let other_poop = other_doc.root_element().last_element_child().unwrap();
    assert_eq!(&svg[poop.range()], &transparent[other_poop.range()]);
}

#[rstest]
#[case::width(|v| Poop::new().with_width(u8::try_from(v).unwrap()), 60, 140)]
#[case::height(|v| Poop::new().with_height(u8::try_from(v).unwrap()), 60, 140)]
#[case::layers(|v| Poop::new().with_layers(u8::try_from(v).unwrap()), 2, 5)]
#[case::tilt(|v| Poop::new().with_tilt(i8::try_from(v).unwrap()), -30, 30)]
#[case::hue(|v| Poop::new().with_hue(u16::try_from(v).unwrap()), 0, 359)]
#[case::saturation(|v| Poop::new().with_saturation(u8::try_from(v).unwrap()), 0, 100)]
#[case::lightness(|v| Poop::new().with_lightness(u8::try_from(v).unwrap()), 0, 100)]
#[case::eye_width(|v| Poop::new().with_eye_width(u8::try_from(v).unwrap()), 50, 150)]
#[case::eye_height(|v| Poop::new().with_eye_height(u8::try_from(v).unwrap()), 50, 150)]
#[case::eye_spacing(|v| Poop::new().with_eye_spacing(u8::try_from(v).unwrap()), 60, 140)]
#[case::pupil_size(|v| Poop::new().with_pupil_size(u8::try_from(v).unwrap()), 50, 150)]
#[case::mouth_width(|v| Poop::new().with_mouth_width(u8::try_from(v).unwrap()), 50, 150)]
#[case::mouth_height(|v| Poop::new().with_mouth_height(u8::try_from(v).unwrap()), 50, 150)]
fn numeric_bounds_change_the_rendered_image(
    #[case] build: fn(i32) -> Poop,
    #[case] min: i32,
    #[case] max: i32,
) {
    let render_value = |value| {
        let svg = build(value).to_svg();
        let bbox = tree(&svg)
            .root()
            .abs_stroke_bounding_box()
            .expect("SVG root should have a stroke bounding box");
        assert!(bbox.width() > 0.0);
        svg
    };
    assert_ne!(render_value(min), render_value(max));
}

#[rstest]
#[case::zero_layers(
    Poop::new().with_layers(0),
    Poop::new().with_layers(limits::MIN_LAYERS),
)]
#[case::width_above_max(
    Poop::new().with_width(limits::MAX_WIDTH + 1),
    Poop::new().with_width(limits::MAX_WIDTH),
)]
#[case::tilt_below_min(
    Poop::new().with_tilt(limits::MIN_TILT - 1),
    Poop::new().with_tilt(limits::MIN_TILT),
)]
#[case::hue_above_max(
    Poop::new().with_hue(limits::MAX_HUE + 1),
    Poop::new().with_hue(limits::MAX_HUE),
)]
fn out_of_range_inputs_render_like_clamped_boundaries(#[case] input: Poop, #[case] boundary: Poop) {
    assert_eq!(input.to_svg(), boundary.to_svg());
}

#[test]
fn body_and_face_follow_proportions() {
    let default = Poop::new().to_svg();
    let scaled = Poop::new().with_width(140).with_height(60).to_svg();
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
    let tall = Poop::new()
        .with_eye_spacing(60)
        .with_pupil_size(50)
        .with_mouth_height(150)
        .to_svg();
    let wide = Poop::new()
        .with_eye_spacing(140)
        .with_pupil_size(150)
        .with_mouth_width(150)
        .to_svg();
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
    let poop = Poop::new()
        .with_width(60)
        .with_height(140)
        .with_eye_spacing(140)
        .with_eye_height(150)
        .with_accessories(vec![
            Accessory::Glasses,
            Accessory::Halo,
            Accessory::ClockNecklace,
        ]);
    let svg = poop.to_svg();
    let glasses = bounds(&svg, "glasses", 0);
    let left_eye = bounds(&svg, "eye", 0);
    assert!(glasses.left() < left_eye.left() && glasses.top() < left_eye.top());
    assert!(bounds(&svg, "halo", 0).bottom() < bounds(&svg, "body", 0).top());
    let face = bounds(&svg, "clock-face", 0);
    near(face.width(), face.height());
    assert!(face.bottom() > bounds(&svg, "body", 0).bottom());
    let tilt = poop.with_tilt(30).to_svg();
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
    let svg = Poop::new()
        .with_width(width)
        .with_height(height)
        .with_tilt(tilt)
        .with_layers(layers)
        .with_eye_spacing(eye_spacing)
        .with_eye_width(eye_width)
        .with_eye_height(150)
        .with_pupil_size(150)
        .with_eye_shape(EyeShape::Crossed)
        .with_mouth_width(150)
        .with_mouth_height(150)
        .with_mouth_shape(MouthShape::TongueOut)
        .with_layer_lines(true)
        .with_accessories(vec![
            hat,
            Accessory::Glasses,
            Accessory::Mustache,
            Accessory::ClockNecklace,
        ])
        .to_svg();
    let bbox = tree(&svg)
        .root()
        .abs_stroke_bounding_box()
        .expect("SVG root should have a stroke bounding box");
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
    fn valid_poop()(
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
    ) -> Poop {
        let (width, height, layers, layer_lines, tilt) = body;
        let (hue, saturation, lightness) = color;
        let (eye_shape, eye_width, eye_height, eye_spacing, pupil_size) = eyes;
        let (mouth_shape, mouth_width, mouth_height) = mouth;
        Poop::new()
            .with_width(width)
            .with_height(height)
            .with_layers(layers)
            .with_layer_lines(layer_lines)
            .with_tilt(tilt)
            .with_hue(hue)
            .with_saturation(saturation)
            .with_lightness(lightness)
            .with_eye_shape(eye_shape)
            .with_eye_width(eye_width)
            .with_eye_height(eye_height)
            .with_eye_spacing(eye_spacing)
            .with_pupil_size(pupil_size)
            .with_mouth_shape(mouth_shape)
            .with_mouth_width(mouth_width)
            .with_mouth_height(mouth_height)
            .with_accessories(accessories)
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
        poop in valid_poop(),
        color in prop::option::of(any::<[u8; 3]>()),
    ) {
        let clear = poop.to_svg();
        let poop = match color {
            Some([r, g, b]) => poop.with_background(Rgb { r, g, b }),
            None => poop,
        };
        let svg = poop.to_svg();
        prop_assert_eq!(&svg, &poop.to_svg());
        let doc = Document::parse(&svg).unwrap();
        prop_assert_eq!(nodes(&doc, "background").count(), usize::from(color.is_some()));
        let poop = poop.without_background();
        prop_assert_eq!(&clear, &poop.to_svg());
        let bbox = tree(&clear)
            .root()
            .abs_stroke_bounding_box()
            .expect("SVG root should have a stroke bounding box");
        prop_assert!(fits(bbox));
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
        let upright = poop.with_tilt(0).to_svg();
        let left = bounds(&upright, "eye", 0);
        let right = bounds(&upright, "eye", 1);
        let mouth = bounds(&upright, "mouth", 0);
        prop_assert!(left.right() < right.left(), "eye overlap: {left:?}, {right:?}");
        prop_assert!(left.bottom().max(right.bottom()) < mouth.top());
    }
}
