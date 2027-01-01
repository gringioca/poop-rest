use axum::Json;
use poopgen::{Accessory, EyeShape, MouthShape, Rgb};
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

#[utoipa::path(
    get,
    path = "/api/attributes",
    responses(    (
        status = 200,
        description = "Supported poop attributes, including allowed values and defaults",
        body = AttributesResponse
    ))
)]
async fn attributes() -> Json<AttributesResponse> {
    Json(AttributesResponse::default())
}

#[derive(Serialize, ToSchema)]
struct AttributesResponse {
    width: NumericAttribute<u8>,
    height: NumericAttribute<u8>,
    layers: NumericAttribute<u8>,
    layer_lines: BooleanAttribute,
    tilt: NumericAttribute<i8>,
    hue: NumericAttribute<u16>,
    saturation: NumericAttribute<u8>,
    lightness: NumericAttribute<u8>,
    #[schema(value_type = EnumAttribute<String>)]
    eye_shape: EnumAttribute<EyeShape>,
    eye_width: NumericAttribute<u8>,
    eye_height: NumericAttribute<u8>,
    eye_spacing: NumericAttribute<u8>,
    pupil_size: NumericAttribute<u8>,
    #[schema(value_type = EnumAttribute<String>)]
    mouth_shape: EnumAttribute<MouthShape>,
    mouth_width: NumericAttribute<u8>,
    mouth_height: NumericAttribute<u8>,
    accessories: EnumListAttribute<Accessory>,
    background: ColorAttribute,
}

impl Default for AttributesResponse {
    fn default() -> Self {
        Self {
            width: NumericAttribute {
                min: poopgen::limits::MIN_WIDTH,
                max: poopgen::limits::MAX_WIDTH,
                default: poopgen::defaults::WIDTH,
            },
            height: NumericAttribute {
                min: poopgen::limits::MIN_HEIGHT,
                max: poopgen::limits::MAX_HEIGHT,
                default: poopgen::defaults::HEIGHT,
            },
            layers: NumericAttribute {
                min: poopgen::limits::MIN_LAYERS,
                max: poopgen::limits::MAX_LAYERS,
                default: poopgen::defaults::LAYERS,
            },
            layer_lines: BooleanAttribute { default: false },
            tilt: NumericAttribute {
                min: poopgen::limits::MIN_TILT,
                max: poopgen::limits::MAX_TILT,
                default: poopgen::defaults::TILT,
            },
            hue: NumericAttribute {
                min: poopgen::limits::MIN_HUE,
                max: poopgen::limits::MAX_HUE,
                default: poopgen::defaults::HUE,
            },
            saturation: NumericAttribute {
                min: poopgen::limits::MIN_SATURATION,
                max: poopgen::limits::MAX_SATURATION,
                default: poopgen::defaults::SATURATION,
            },
            lightness: NumericAttribute {
                min: poopgen::limits::MIN_LIGHTNESS,
                max: poopgen::limits::MAX_LIGHTNESS,
                default: poopgen::defaults::LIGHTNESS,
            },
            eye_shape: EnumAttribute {
                values: EyeShape::ALL,
                default: poopgen::defaults::EYE_SHAPE,
            },
            eye_width: NumericAttribute {
                min: poopgen::limits::MIN_EYE_WIDTH,
                max: poopgen::limits::MAX_EYE_WIDTH,
                default: poopgen::defaults::EYE_WIDTH,
            },
            eye_height: NumericAttribute {
                min: poopgen::limits::MIN_EYE_HEIGHT,
                max: poopgen::limits::MAX_EYE_HEIGHT,
                default: poopgen::defaults::EYE_HEIGHT,
            },
            eye_spacing: NumericAttribute {
                min: poopgen::limits::MIN_EYE_SPACING,
                max: poopgen::limits::MAX_EYE_SPACING,
                default: poopgen::defaults::EYE_SPACING,
            },
            pupil_size: NumericAttribute {
                min: poopgen::limits::MIN_PUPIL_SIZE,
                max: poopgen::limits::MAX_PUPIL_SIZE,
                default: poopgen::defaults::PUPIL_SIZE,
            },
            mouth_shape: EnumAttribute {
                values: MouthShape::ALL,
                default: poopgen::defaults::MOUTH_SHAPE,
            },
            mouth_width: NumericAttribute {
                min: poopgen::limits::MIN_MOUTH_WIDTH,
                max: poopgen::limits::MAX_MOUTH_WIDTH,
                default: poopgen::defaults::MOUTH_WIDTH,
            },
            mouth_height: NumericAttribute {
                min: poopgen::limits::MIN_MOUTH_HEIGHT,
                max: poopgen::limits::MAX_MOUTH_HEIGHT,
                default: poopgen::defaults::MOUTH_HEIGHT,
            },
            accessories: EnumListAttribute {
                values: Accessory::ALL,
                default: poopgen::defaults::ACCESSORIES.to_vec(),
            },
            background: ColorAttribute {
                default: None,
                format: "RRGGBB",
            },
        }
    }
}
#[derive(Serialize, ToSchema)]
struct NumericAttribute<T> {
    min: T,
    max: T,
    default: T,
}

#[derive(Serialize, ToSchema)]
struct BooleanAttribute {
    default: bool,
}

#[derive(Serialize, ToSchema)]
struct EnumAttribute<T: 'static> {
    values: &'static [T],
    default: T,
}

#[derive(Serialize, ToSchema)]
struct EnumListAttribute<T: 'static> {
    values: &'static [T],
    default: Vec<T>,
}

#[derive(Serialize, ToSchema)]
struct ColorAttribute {
    #[schema(required = true)]
    default: Option<Rgb>,
    format: &'static str,
}

pub(super) fn router() -> OpenApiRouter {
    OpenApiRouter::default().routes(routes!(attributes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;
    use axum::http::header;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use serde_json::{Value, json};
    use tower::ServiceExt;

    #[tokio::test]
    async fn attributes_endpoint_returns_metadata() {
        const PATH_STR: &str = "/api/attributes";
        let (app, _) = router().split_for_parts();
        let response = app
            .oneshot(
                Request::builder()
                    .uri(PATH_STR)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");

        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();

        let actual: Value = serde_json::from_slice(&body).unwrap();

        let expected = json!({
            "width": {
                "min": poopgen::limits::MIN_WIDTH,
                "max": poopgen::limits::MAX_WIDTH,
                "default": poopgen::defaults::WIDTH
            },
            "height": {
                "min": poopgen::limits::MIN_HEIGHT,
                "max": poopgen::limits::MAX_HEIGHT,
                "default": poopgen::defaults::HEIGHT
            },
            "layers": {
                "min": poopgen::limits::MIN_LAYERS,
                "max": poopgen::limits::MAX_LAYERS,
                "default": poopgen::defaults::LAYERS
            },
            "layer_lines": {
                "default": poopgen::defaults::LAYER_LINES
            },
            "tilt": {
                "min": poopgen::limits::MIN_TILT,
                "max": poopgen::limits::MAX_TILT,
                "default": poopgen::defaults::TILT
            },
            "hue": {
                "min": poopgen::limits::MIN_HUE,
                "max": poopgen::limits::MAX_HUE,
                "default": poopgen::defaults::HUE
            },
            "saturation": {
                "min": poopgen::limits::MIN_SATURATION,
                "max": poopgen::limits::MAX_SATURATION,
                "default": poopgen::defaults::SATURATION
            },
            "lightness": {
                "min": poopgen::limits::MIN_LIGHTNESS,
                "max": poopgen::limits::MAX_LIGHTNESS,
                "default": poopgen::defaults::LIGHTNESS
            },
            "eye_shape": {
                "values": EyeShape::ALL,
                "default": poopgen::defaults::EYE_SHAPE
            },
            "eye_width": {
                "min": poopgen::limits::MIN_EYE_WIDTH,
                "max": poopgen::limits::MAX_EYE_WIDTH,
                "default": poopgen::defaults::EYE_WIDTH
            },
            "eye_height": {
                "min": poopgen::limits::MIN_EYE_HEIGHT,
                "max": poopgen::limits::MAX_EYE_HEIGHT,
                "default": poopgen::defaults::EYE_HEIGHT
            },
            "eye_spacing": {
                "min": poopgen::limits::MIN_EYE_SPACING,
                "max": poopgen::limits::MAX_EYE_SPACING,
                "default": poopgen::defaults::EYE_SPACING
            },
            "pupil_size": {
                "min": poopgen::limits::MIN_PUPIL_SIZE,
                "max": poopgen::limits::MAX_PUPIL_SIZE,
                "default": poopgen::defaults::PUPIL_SIZE
            },
            "mouth_shape": {
                "values": MouthShape::ALL,
                "default": poopgen::defaults::MOUTH_SHAPE
            },
            "mouth_width": {
                "min": poopgen::limits::MIN_MOUTH_WIDTH,
                "max": poopgen::limits::MAX_MOUTH_WIDTH,
                "default": poopgen::defaults::MOUTH_WIDTH
            },
            "mouth_height": {
                "min": poopgen::limits::MIN_MOUTH_HEIGHT,
                "max": poopgen::limits::MAX_MOUTH_HEIGHT,
                "default": poopgen::defaults::MOUTH_HEIGHT
            },
            "accessories": {
                "values": Accessory::ALL,
                "default": poopgen::defaults::ACCESSORIES
            },
            "background": {
                "default": null,
                "format": "RRGGBB"
            }
        });

        assert_eq!(actual, expected);
    }
}
