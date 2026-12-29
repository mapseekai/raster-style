use crate::schema::{has_extension, MOSAIC_SCHEMA_URL};
use serde_json::Value;

use crate::error::{Error, Result};

fn array(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn number(value: &Value) -> f64 {
    value.as_f64().expect("schema-validated number")
}
fn increasing(values: &[Value]) -> bool {
    values
        .windows(2)
        .all(|pair| number(&pair[0]) < number(&pair[1]))
}
fn require(condition: bool, path: &str, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(Error::new("E_SEMANTIC", message).at(path))
    }
}

/// Static cross-field validation. Source bindings and expression evaluation are not performed here.
pub(crate) fn validate_semantics(style: &Value) -> Result<()> {
    let channel_spec = &style["renderer"];
    let channels = if let Some(bands) = channel_spec.get("bidx") {
        array(bands).len()
    } else if let Some(expression) = channel_spec["expression"].as_str() {
        expression.split(';').count()
    } else {
        1
    };
    let renderer = channel_spec;
    let renderer_type = renderer["type"].as_str().unwrap_or_default();
    require(
        channels == if renderer_type == "rgb" { 3 } else { 1 },
        "renderer",
        "Renderer channel cardinality mismatch",
    )?;
    let stretch = &style["stretch"];
    for (key, path) in [("rescale", "stretch.rescale"), ("curves", "stretch.curves")] {
        if let Some(values) = stretch.get(key) {
            let count = array(values).len();
            require(
                count == 1 || count == channels,
                path,
                "Expected one value or one per channel",
            )?;
        }
    }
    for pair in array(&stretch["rescale"]) {
        require(
            number(&pair[0]) < number(&pair[1]),
            "stretch.rescale",
            "Range must increase",
        )?;
    }
    if let Some(pair) = stretch.get("percentiles") {
        require(
            number(&pair[0]) < number(&pair[1]),
            "stretch.percentiles",
            "Percentiles must increase",
        )?;
    }
    for curve in array(&stretch["curves"]) {
        require(
            array(curve)
                .iter()
                .all(|point| (0.0..=1.0).contains(&number(&point[1]))),
            "stretch.curves",
            "Curve output must be in [0,1]",
        )?;
        require(
            array(curve).windows(2).all(|pair| {
                number(&pair[0][0]) < number(&pair[1][0])
                    && number(&pair[0][1]) <= number(&pair[1][1])
            }),
            "stretch.curves",
            "Curve must be monotonic",
        )?;
    }
    let color_map = &renderer["color_mapping"];
    if renderer.get("colormap").is_some()
        && stretch["method"].as_str().unwrap_or("none") == "none"
        && style["effects"].get("color_formula").is_none()
    {
        require(
            stretch.get("range_policy").is_none(),
            "stretch.range_policy",
            "Native data colormaps use their own boundaries",
        )?;
    }
    let bypass = ["categorized", "single_color", "hillshade"].contains(&renderer_type)
        || color_map["domain"] == "data";
    if bypass {
        require(
            stretch["method"].as_str().unwrap_or("none") == "none",
            "stretch.method",
            "Data-domain renderer must bypass stretch",
        )?;
        require(
            style["effects"].get("color_formula").is_none(),
            "effects.color_formula",
            "Data-domain renderer must bypass color formula",
        )?;
        require(
            stretch.get("range_policy").is_none(),
            "stretch.range_policy",
            "Range policy requires a display-domain stretch",
        )?;
    }
    match color_map["mode"].as_str() {
        Some("continuous") => {
            let stops = array(&color_map["stops"]);
            require(
                stops
                    .windows(2)
                    .all(|pair| number(&pair[0]["value"]) < number(&pair[1]["value"])),
                "renderer.color_mapping.stops",
                "Stops must increase",
            )?;
            if color_map["domain"] == "normalized" {
                require(
                    stops
                        .iter()
                        .all(|stop| (0.0..=1.0).contains(&number(&stop["value"]))),
                    "renderer.color_mapping.stops",
                    "Normalized stops must be in [0,1]",
                )?;
            }
        }
        Some("discrete") => {
            let breaks = array(&color_map["breaks"]);
            require(
                array(&color_map["colors"]).len() + 1 == breaks.len(),
                "renderer.color_mapping",
                "Break/color cardinality mismatch",
            )?;
            require(
                increasing(breaks),
                "renderer.color_mapping.breaks",
                "Breaks must increase",
            )?;
        }
        Some("exact") => {
            let mut values: Vec<f64> = array(&color_map["entries"])
                .iter()
                .map(|entry| number(&entry["value"]))
                .collect();
            values.sort_by(f64::total_cmp);
            require(
                values.windows(2).all(|pair| pair[0] != pair[1]),
                "renderer.color_mapping.entries",
                "Exact keys must be unique",
            )?;
        }
        _ => {}
    }
    let mosaic = if has_extension(style, MOSAIC_SCHEMA_URL) {
        &style["raster:mosaic"]
    } else {
        &Value::Null
    };
    if renderer_type == "categorized" {
        for (key, path) in [
            ("read", "resampling.read"),
            ("reproject", "resampling.reproject"),
        ] {
            if let Some(value) = style["resampling"].get(key) {
                require(
                    value == "nearest" || value == "mode",
                    path,
                    "Categorical rendering requires nearest or mode",
                )?;
            }
        }
        require(
            mosaic["pixel_selection"] != "mean" && mosaic["pixel_selection"] != "median",
            "raster:mosaic.pixel_selection",
            "Categorical rendering forbids arithmetic mosaic",
        )?;
    }
    if color_map["mode"] == "source" {
        require(
            style["calibration"]["mode"].as_str().unwrap_or("none") == "none",
            "calibration.mode",
            "Source palettes require unmodified category values",
        )?;
    }
    let mut bands: Vec<f64> = array(&style["calibration"]["coefficients"])
        .iter()
        .map(|item| number(&item["band"]))
        .collect();
    bands.sort_by(f64::total_cmp);
    require(
        bands.windows(2).all(|pair| pair[0] != pair[1]),
        "calibration",
        "Duplicate calibration band",
    )?;
    if let Some(rank) = mosaic.get("rank_channel") {
        require(
            mosaic["pixel_selection"] == "highest" || mosaic["pixel_selection"] == "lowest",
            "raster:mosaic.rank_channel",
            "Rank applies only to highest/lowest",
        )?;
        if mosaic["stage"] == "after_channels" {
            require(
                number(rank) <= channels as f64,
                "raster:mosaic.rank_channel",
                "Rank channel is out of bounds",
            )?;
        } else if renderer.get("bidx").is_some() || renderer.get("index").is_some() {
            let mut inputs: Vec<u64> = array(&renderer["bidx"])
                .iter()
                .map(|band| number(band) as u64)
                .collect();
            if let Some(bindings) = renderer["index"]["bindings"].as_object() {
                inputs.extend(bindings.values().map(|band| number(band) as u64));
            }
            inputs.sort_unstable();
            inputs.dedup();
            require(
                number(rank) <= inputs.len() as f64,
                "raster:mosaic.rank_channel",
                "Rank channel exceeds the distinct input band count",
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn data_domain_errors_identify_the_offending_operation() {
        let formula = json!([{"op":"gamma", "channels":"r", "value":2}]);
        let mut style = json!({
            "version":"3.0",
            "renderer":{"type":"single_color", "bidx":[1], "color":"#000000"},
            "effects":{"color_formula":formula}
        });
        for method in [None, Some("none"), Some("minmax")] {
            if let Some(method) = method {
                style["stretch"] = json!({"method":method});
            }
            let error = crate::Style::from_value(style.clone()).unwrap_err();
            assert_eq!(error.code, "E_SEMANTIC");
            let expected = if method == Some("minmax") {
                "stretch.method"
            } else {
                "effects.color_formula"
            };
            assert_eq!(error.path, expected);
        }
        style["stretch"] = json!({"method":"none"});
        style["effects"] = json!({"post_color_formula":formula});
        crate::Style::from_value(style).unwrap();
    }

    #[test]
    fn semantic_errors_use_v3_field_paths() {
        let cases = [
            (
                "renderer",
                json!({"version":"3.0", "renderer":{"type":"rgb", "bidx":[1]}}),
            ),
            (
                "stretch.rescale",
                json!({
                    "version":"3.0", "renderer":{"type":"gray", "bidx":[1]},
                    "stretch":{"method":"linear", "rescale":[[0,1],[0,2]]}
                }),
            ),
            (
                "stretch.method",
                json!({
                    "version":"3.0",
                    "renderer":{"type":"single_color", "bidx":[1], "color":"#000000"},
                    "stretch":{"method":"minmax"}
                }),
            ),
            (
                "renderer.color_mapping.stops",
                json!({
                    "version":"3.0",
                    "renderer":{
                        "type":"pseudocolor", "bidx":[1],
                        "color_mapping":{
                            "mode":"continuous", "domain":"normalized",
                            "stops":[{"value":1,"color":"#000000"},{"value":0,"color":"#ffffff"}]
                        }
                    }
                }),
            ),
            (
                "resampling.read",
                json!({
                    "version":"3.0",
                    "renderer":{"type":"categorized", "bidx":[1], "colormap_name":"landcover"},
                    "resampling":{"read":"bilinear"}
                }),
            ),
            (
                "raster:mosaic.rank_channel",
                json!({
                    "version":"3.0", "renderer":{"type":"gray", "bidx":[1]},
                    "extensions":[MOSAIC_SCHEMA_URL],
                    "raster:mosaic":{
                        "pixel_selection":"highest", "stage":"after_channels", "rank_channel":2
                    }
                }),
            ),
        ];
        for (path, document) in cases {
            let error = crate::Style::from_value(document).unwrap_err();
            assert_eq!(error.code, "E_SEMANTIC", "{path}");
            assert_eq!(error.path, path);
        }
    }
}
