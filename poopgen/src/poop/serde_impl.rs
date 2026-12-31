use crate::attributes::Attributes;
use crate::errors::{PoopValidationError, RangeViolation};
use crate::render::RenderOptions;
use crate::{Accessory, EyeShape, MouthShape, Poop, Rgb, limits};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FlatPoop {
    width: u8,
    height: u8,
    layers: u8,
    layer_lines: bool,
    tilt: i8,
    hue: u16,
    saturation: u8,
    lightness: u8,
    eye_shape: EyeShape,
    eye_width: u8,
    eye_height: u8,
    eye_spacing: u8,
    pupil_size: u8,
    mouth_shape: MouthShape,
    mouth_width: u8,
    mouth_height: u8,
    accessories: Vec<Accessory>,

    #[serde(deserialize_with = "serde::Deserialize::deserialize")]
    background: Option<Rgb>,
}

fn validate_range<T>(field: &'static str, value: T, min: T, max: T) -> Result<(), RangeViolation>
where
    T: Copy + Ord + Into<i32>,
{
    if (min..=max).contains(&value) {
        Ok(())
    } else {
        Err(RangeViolation {
            field,
            value: value.into(),
            min: min.into(),
            max: max.into(),
        })
    }
}

impl TryFrom<FlatPoop> for Poop {
    type Error = PoopValidationError;

    fn try_from(input: FlatPoop) -> Result<Self, Self::Error> {
        let violations: Vec<_> = [
            validate_range("width", input.width, limits::MIN_WIDTH, limits::MAX_WIDTH),
            validate_range(
                "height",
                input.height,
                limits::MIN_HEIGHT,
                limits::MAX_HEIGHT,
            ),
            validate_range(
                "layers",
                input.layers,
                limits::MIN_LAYERS,
                limits::MAX_LAYERS,
            ),
            validate_range("tilt", input.tilt, limits::MIN_TILT, limits::MAX_TILT),
            validate_range("hue", input.hue, limits::MIN_HUE, limits::MAX_HUE),
            validate_range(
                "saturation",
                input.saturation,
                limits::MIN_SATURATION,
                limits::MAX_SATURATION,
            ),
            validate_range(
                "lightness",
                input.lightness,
                limits::MIN_LIGHTNESS,
                limits::MAX_LIGHTNESS,
            ),
            validate_range(
                "eye_width",
                input.eye_width,
                limits::MIN_EYE_WIDTH,
                limits::MAX_EYE_WIDTH,
            ),
            validate_range(
                "eye_height",
                input.eye_height,
                limits::MIN_EYE_HEIGHT,
                limits::MAX_EYE_HEIGHT,
            ),
            validate_range(
                "eye_spacing",
                input.eye_spacing,
                limits::MIN_EYE_SPACING,
                limits::MAX_EYE_SPACING,
            ),
            validate_range(
                "pupil_size",
                input.pupil_size,
                limits::MIN_PUPIL_SIZE,
                limits::MAX_PUPIL_SIZE,
            ),
            validate_range(
                "mouth_width",
                input.mouth_width,
                limits::MIN_MOUTH_WIDTH,
                limits::MAX_MOUTH_WIDTH,
            ),
            validate_range(
                "mouth_height",
                input.mouth_height,
                limits::MIN_MOUTH_HEIGHT,
                limits::MAX_MOUTH_HEIGHT,
            ),
        ]
        .into_iter()
        .filter_map(Result::err)
        .collect();

        if !violations.is_empty() {
            return Err(PoopValidationError { violations });
        }

        Ok(Poop {
            attributes: Attributes {
                width: input.width,
                height: input.height,
                layers: input.layers,
                layer_lines: input.layer_lines,
                tilt: input.tilt,
                hue: input.hue,
                saturation: input.saturation,
                lightness: input.lightness,
                eye_shape: input.eye_shape,
                eye_width: input.eye_width,
                eye_height: input.eye_height,
                eye_spacing: input.eye_spacing,
                pupil_size: input.pupil_size,
                mouth_shape: input.mouth_shape,
                mouth_width: input.mouth_width,
                mouth_height: input.mouth_height,
                accessories: Default::default(),
            },
            render_options: RenderOptions {
                background: input.background,
            },
        }
        .with_accessories(input.accessories))
    }
}
