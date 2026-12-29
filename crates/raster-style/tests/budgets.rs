use raster_style::{Codec, Options, SchemaRegistry, Style};
use serde_json::{json, Value};

const EXTENSION: &str = "https://example.test/budgets/v1/schema.json";

fn style_with_array(count: usize) -> Value {
    json!({
        "version": "3.0",
        "renderer": {"type": "gray", "bidx": [1]},
        "extensions": [EXTENSION],
        "vendor": vec![0; count],
        "effects": {"color_formula": [{"op": "gamma", "value": 1}]}
    })
}

#[test]
fn normalization_checks_the_complete_document_budget() {
    // The input has 14 nodes besides the array items; normalization adds channels.
    let accepted = style_with_array(300_000 - 15).to_string();
    let style = Style::from_json(&accepted).unwrap();
    assert_eq!(Style::from_json(&style.to_json().unwrap()).unwrap(), style);
    assert_eq!(
        style.as_value()["effects"]["color_formula"][0]["channels"],
        "r"
    );

    let over = style_with_array(300_000 - 13).to_string();
    assert_eq!(Style::from_json(&over).unwrap_err().code, "E_LIMIT");
    let rejected = style_with_array(300_000 - 14);
    let text = rejected.to_string();
    assert_eq!(Style::from_json(&text).unwrap_err().code, "E_LIMIT");
    assert_eq!(Style::from_value(rejected).unwrap_err().code, "E_LIMIT");
    assert!(serde_json::from_str::<Style>(&text).is_err());

    let mut registry = SchemaRegistry::new().unwrap();
    registry
        .register(json!({"$id": EXTENSION, "properties": {"vendor": {"type": "array"}}}))
        .unwrap();
    assert!(
        registry
            .parse_json(&accepted)
            .unwrap()
            .validation()
            .complete
    );
    assert_eq!(registry.parse_json(&text).unwrap_err().code, "E_LIMIT");
}

#[test]
fn query_fragments_share_one_document_node_budget() {
    let codec = Codec::new(Options {
        max_query_bytes: 3_000_000,
        ..Options::default()
    })
    .unwrap();
    for (count, accepted) in [(300_000 - 9, true), (300_000 - 8, false)] {
        let items = vec!["0"; count].join("%2C");
        let query = format!(
            "version=3.0&type=gray&bidx=1&extensions=%5B%22{EXTENSION}%22%5D&extension_fields=%7B%22vendor%22%3A%5B{items}%5D%7D"
        );
        assert_eq!(
            raster_style::decode_query(&query).unwrap_err().code,
            "E_LIMIT"
        );
        let result = codec.decode_query(&query);
        if accepted {
            let style = result.unwrap();
            assert_eq!(Style::from_json(&style.to_json().unwrap()).unwrap(), style);
        } else {
            assert_eq!(result.unwrap_err().code, "E_LIMIT");
        }
    }
}

#[test]
fn owned_values_reject_excessive_depth_before_serialization() {
    fn nested(depth: usize) -> Value {
        (0..depth).fold(Value::Null, |value, _| Value::Array(vec![value]))
    }

    let mut registry = SchemaRegistry::new().unwrap();
    for depth in [65, 512] {
        assert_eq!(
            Style::from_value(nested(depth)).unwrap_err().code,
            "E_LIMIT"
        );
        assert_eq!(
            registry.register(nested(depth)).unwrap_err().code,
            "E_LIMIT"
        );
    }
    let valid = json!({"version":"3.0", "renderer":{"type":"gray", "bidx":[1]}});
    assert!(Style::from_value(valid).unwrap().validation().complete);
    assert!(
        registry
            .parse_json(r#"{"version":"3.0","renderer":{"type":"gray","bidx":[1]}}"#)
            .unwrap()
            .validation()
            .complete
    );
}

#[test]
fn query_byte_budget_applies_before_expression_trimming() {
    const LIMIT: usize = 2 * 1024 * 1024;
    let codec = Codec::new(Options {
        max_query_bytes: 3_000_000,
        ..Options::default()
    })
    .unwrap();
    let empty = json!({"version":"3.0","renderer":{"type":"gray","expression":"b1"},"extensions":[EXTENSION],"vendor":""});
    let padding = "x".repeat(LIMIT - empty.to_string().len());
    let query = format!(
        "version=3.0&type=gray&expression=b1&extensions=%5B%22{EXTENSION}%22%5D&extension_fields=%7B%22vendor%22%3A%22{padding}%22%7D"
    );
    let accepted = codec.decode_query(&query).unwrap();
    assert_eq!(accepted.to_json().unwrap().len(), LIMIT);
    let oversized = query.replace("expression=b1", "expression=%20b1");
    assert!(matches!(codec.decode_query(&oversized), Err(err) if err.code == "E_LIMIT"));
}
