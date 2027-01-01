use crate::poop::Poop;
use axum::Json;
use poopgen::{Accessory, EyeShape, MouthShape, Rgb};
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

#[utoipa::path(
    get,
    path = "/api/attributes",
    responses(
        (
            status = 200,
            description = "Supported poop attributes, including allowed values and defaults",
            body = AttributesResponse
        )
    )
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
                default: Poop::default().width,
            },
            height: NumericAttribute {
                min: poopgen::limits::MIN_HEIGHT,
                max: poopgen::limits::MAX_HEIGHT,
                default: Poop::default().height,
            },
            layers: NumericAttribute {
                min: poopgen::limits::MIN_LAYERS,
                max: poopgen::limits::MAX_LAYERS,
                default: Poop::default().layers,
            },
            layer_lines: BooleanAttribute {
                default: Poop::default().layer_lines,
            },
            tilt: NumericAttribute {
                min: poopgen::limits::MIN_TILT,
                max: poopgen::limits::MAX_TILT,
                default: Poop::default().tilt,
            },
            hue: NumericAttribute {
                min: poopgen::limits::MIN_HUE,
                max: poopgen::limits::MAX_HUE,
                default: Poop::default().hue,
            },
            saturation: NumericAttribute {
                min: poopgen::limits::MIN_SATURATION,
                max: poopgen::limits::MAX_SATURATION,
                default: Poop::default().saturation,
            },
            lightness: NumericAttribute {
                min: poopgen::limits::MIN_LIGHTNESS,
                max: poopgen::limits::MAX_LIGHTNESS,
                default: Poop::default().lightness,
            },
            eye_shape: EnumAttribute {
                values: EyeShape::ALL,
                default: Poop::default().eye_shape,
            },
            eye_width: NumericAttribute {
                min: poopgen::limits::MIN_EYE_WIDTH,
                max: poopgen::limits::MAX_EYE_WIDTH,
                default: Poop::default().eye_width,
            },
            eye_height: NumericAttribute {
                min: poopgen::limits::MIN_EYE_HEIGHT,
                max: poopgen::limits::MAX_EYE_HEIGHT,
                default: Poop::default().eye_height,
            },
            eye_spacing: NumericAttribute {
                min: poopgen::limits::MIN_EYE_SPACING,
                max: poopgen::limits::MAX_EYE_SPACING,
                default: Poop::default().eye_spacing,
            },
            pupil_size: NumericAttribute {
                min: poopgen::limits::MIN_PUPIL_SIZE,
                max: poopgen::limits::MAX_PUPIL_SIZE,
                default: Poop::default().pupil_size,
            },
            mouth_shape: EnumAttribute {
                values: MouthShape::ALL,
                default: Poop::default().mouth_shape,
            },
            mouth_width: NumericAttribute {
                min: poopgen::limits::MIN_MOUTH_WIDTH,
                max: poopgen::limits::MAX_MOUTH_WIDTH,
                default: Poop::default().mouth_width,
            },
            mouth_height: NumericAttribute {
                min: poopgen::limits::MIN_MOUTH_HEIGHT,
                max: poopgen::limits::MAX_MOUTH_HEIGHT,
                default: Poop::default().mouth_height,
            },
            accessories: EnumListAttribute {
                values: Accessory::ALL,
                default: Poop::default().accessories,
            },
            background: ColorAttribute {
                default: Poop::default().background,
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
                "default": Poop::default().width
            },
            "height": {
                "min": poopgen::limits::MIN_HEIGHT,
                "max": poopgen::limits::MAX_HEIGHT,
                "default": Poop::default().height
            },
            "layers": {
                "min": poopgen::limits::MIN_LAYERS,
                "max": poopgen::limits::MAX_LAYERS,
                "default": Poop::default().layers
            },
            "layer_lines": {
                "default": Poop::default().layer_lines
            },
            "tilt": {
                "min": poopgen::limits::MIN_TILT,
                "max": poopgen::limits::MAX_TILT,
                "default": Poop::default().tilt
            },
            "hue": {
                "min": poopgen::limits::MIN_HUE,
                "max": poopgen::limits::MAX_HUE,
                "default": Poop::default().hue
            },
            "saturation": {
                "min": poopgen::limits::MIN_SATURATION,
                "max": poopgen::limits::MAX_SATURATION,
                "default": Poop::default().saturation
            },
            "lightness": {
                "min": poopgen::limits::MIN_LIGHTNESS,
                "max": poopgen::limits::MAX_LIGHTNESS,
                "default": Poop::default().lightness
            },
            "eye_shape": {
                "values": EyeShape::ALL,
                "default": Poop::default().eye_shape
            },
            "eye_width": {
                "min": poopgen::limits::MIN_EYE_WIDTH,
                "max": poopgen::limits::MAX_EYE_WIDTH,
                "default": Poop::default().eye_width,
            },
            "eye_height": {
                "min": poopgen::limits::MIN_EYE_HEIGHT,
                "max": poopgen::limits::MAX_EYE_HEIGHT,
                "default": Poop::default().eye_height
            },
            "eye_spacing": {
                "min": poopgen::limits::MIN_EYE_SPACING,
                "max": poopgen::limits::MAX_EYE_SPACING,
                "default": Poop::default().eye_spacing,
            },
            "pupil_size": {
                "min": poopgen::limits::MIN_PUPIL_SIZE,
                "max": poopgen::limits::MAX_PUPIL_SIZE,
                "default": Poop::default().pupil_size,
            },
            "mouth_shape": {
                "values": MouthShape::ALL,
                "default": Poop::default().mouth_shape,
            },
            "mouth_width": {
                "min": poopgen::limits::MIN_MOUTH_WIDTH,
                "max": poopgen::limits::MAX_MOUTH_WIDTH,
                "default": Poop::default().mouth_width,
            },
            "mouth_height": {
                "min": poopgen::limits::MIN_MOUTH_HEIGHT,
                "max": poopgen::limits::MAX_MOUTH_HEIGHT,
                "default": Poop::default().mouth_height,
            },
            "accessories": {
                "values": Accessory::ALL,
                "default": Poop::default().accessories,
            },
            "background": {
                "default": Poop::default().background,
                "format": "RRGGBB"
            }
        });

        assert_eq!(actual, expected);
    }
}
