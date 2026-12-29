use std::cell::Cell;
use std::fmt;

use serde::de::{self, DeserializeSeed, EnumAccess, MapAccess, SeqAccess, VariantAccess, Visitor};
use serde_json::{Map, Number, Value};

use crate::error::{Error, Result};

pub const MAX_JSON_BYTES: usize = 2 * 1024 * 1024;
const MAX_DEPTH: usize = 64;
const MAX_NODES: usize = 300_000;

#[derive(Clone, Copy)]
pub(crate) struct StrictSeed<'a> {
    depth: usize,
    nodes: &'a Cell<usize>,
}

enum ObjectKey {
    Field(String),
    Number,
}

struct ObjectKeySeed;

impl<'de> DeserializeSeed<'de> for ObjectKeySeed {
    type Value = ObjectKey;

    fn deserialize<D: de::Deserializer<'de>>(
        self,
        deserializer: D,
    ) -> std::result::Result<ObjectKey, D::Error> {
        // Real JSON keys preserve enum dispatch; serde_json's synthetic number key bypasses it.
        deserializer.deserialize_enum("JsonObjectKey", &[], self)
    }
}

impl<'de> Visitor<'de> for ObjectKeySeed {
    type Value = ObjectKey;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a JSON object key")
    }

    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> std::result::Result<ObjectKey, A::Error> {
        let (key, variant) = data.variant::<String>()?;
        variant.unit_variant()?;
        Ok(ObjectKey::Field(key))
    }

    fn visit_str<E: de::Error>(self, key: &str) -> std::result::Result<ObjectKey, E> {
        Ok(if key == "$serde_json::private::Number" {
            ObjectKey::Number
        } else {
            ObjectKey::Field(key.into())
        })
    }

    fn visit_string<E: de::Error>(self, key: String) -> std::result::Result<ObjectKey, E> {
        self.visit_str(&key)
    }
}

impl<'a> StrictSeed<'a> {
    pub(crate) fn root(nodes: &'a Cell<usize>) -> Self {
        Self { depth: 0, nodes }
    }
    fn child(self) -> Self {
        Self {
            depth: self.depth + 1,
            nodes: self.nodes,
        }
    }
}

impl<'de> DeserializeSeed<'de> for StrictSeed<'_> {
    type Value = Value;
    fn deserialize<D: de::Deserializer<'de>>(
        self,
        deserializer: D,
    ) -> std::result::Result<Value, D::Error> {
        self.nodes.set(self.nodes.get() + 1);
        if self.depth > MAX_DEPTH || self.nodes.get() > MAX_NODES {
            return Err(de::Error::custom("JSON complexity budget exceeded"));
        }
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for StrictSeed<'_> {
    type Value = Value;
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a finite JSON value without duplicate keys")
    }
    fn visit_bool<E: de::Error>(self, value: bool) -> std::result::Result<Value, E> {
        Ok(Value::Bool(value))
    }
    fn visit_unit<E: de::Error>(self) -> std::result::Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_str<E: de::Error>(self, value: &str) -> std::result::Result<Value, E> {
        Ok(Value::String(value.into()))
    }
    fn visit_string<E: de::Error>(self, value: String) -> std::result::Result<Value, E> {
        Ok(Value::String(value))
    }
    fn visit_i64<E: de::Error>(self, value: i64) -> std::result::Result<Value, E> {
        self.visit_f64(value as f64)
    }
    fn visit_u64<E: de::Error>(self, value: u64) -> std::result::Result<Value, E> {
        self.visit_f64(value as f64)
    }
    fn visit_f64<E: de::Error>(self, value: f64) -> std::result::Result<Value, E> {
        Number::from_f64(value)
            .map(Value::Number)
            .ok_or_else(|| E::custom("JSON numbers must be finite"))
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut sequence: A) -> std::result::Result<Value, A::Error> {
        let mut values = Vec::new();
        while let Some(value) = sequence.next_element_seed(self.child())? {
            values.push(value);
        }
        Ok(Value::Array(values))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> std::result::Result<Value, A::Error> {
        let mut values = Map::new();
        while let Some(key) = map.next_key_seed(ObjectKeySeed)? {
            let key = match key {
                ObjectKey::Field(key) => key,
                ObjectKey::Number => {
                    if !values.is_empty() {
                        return Err(de::Error::custom(
                            "Synthetic JSON number mixed with object keys",
                        ));
                    }
                    let text = map.next_value::<String>()?;
                    let number = serde_json::from_str::<f64>(&text).map_err(de::Error::custom)?;
                    if map.next_key::<de::IgnoredAny>()?.is_some() {
                        return Err(de::Error::custom(
                            "Synthetic JSON number has extra map entries",
                        ));
                    }
                    return self.visit_f64(number);
                }
            };
            if values.contains_key(&key) {
                return Err(de::Error::custom("Duplicate JSON key"));
            }
            values.insert(key, map.next_value_seed(self.child())?);
        }
        Ok(Value::Object(values))
    }
}

pub(crate) fn parse_strict(text: &str) -> Result<Value> {
    if text.len() > MAX_JSON_BYTES {
        return Err(Error::new("E_LIMIT", "JSON byte budget exceeded"));
    }
    let mut deserializer = serde_json::Deserializer::from_str(text);
    let nodes = Cell::new(0);
    let value = StrictSeed::root(&nodes)
        .deserialize(&mut deserializer)
        .map_err(|error| {
            if error.to_string().contains("complexity budget") {
                Error::new("E_LIMIT", "JSON complexity budget exceeded")
            } else {
                Error::new(
                    "E_JSON",
                    "Malformed JSON, duplicate key, or invalid Unicode/number",
                )
            }
        })?;
    deserializer
        .end()
        .map_err(|_| Error::new("E_JSON", "Trailing JSON content"))?;
    Ok(value)
}

pub(crate) fn canonical_value(value: &Value) -> Result<String> {
    check_budget(value)?;
    let text = serde_json_canonicalizer::to_string(value)
        .map_err(|_| Error::new("E_JSON", "JCS serialization failed"))?;
    if text.len() > MAX_JSON_BYTES {
        return Err(Error::new("E_LIMIT", "JSON byte budget exceeded"));
    }
    Ok(text)
}

pub(crate) fn normalize_value(value: Value) -> Result<Value> {
    let text = canonical_value(&value);
    if text.is_err() {
        // Rejected owned values may be too deep for Value's recursive drop.
        let mut pending = vec![value];
        while let Some(value) = pending.pop() {
            match value {
                Value::Array(items) => pending.extend(items),
                Value::Object(fields) => pending.extend(fields.into_iter().map(|(_, value)| value)),
                _ => {}
            }
        }
    }
    parse_strict(&text?)
}

fn check_budget(value: &Value) -> Result<()> {
    fn visit(value: &Value, depth: usize, nodes: &mut usize) -> Result<()> {
        *nodes += 1;
        if depth > MAX_DEPTH || *nodes > MAX_NODES {
            return Err(Error::new("E_LIMIT", "JSON complexity budget exceeded"));
        }
        match value {
            Value::Array(items) => {
                for item in items {
                    visit(item, depth + 1, nodes)?;
                }
            }
            Value::Object(fields) => {
                for item in fields.values() {
                    visit(item, depth + 1, nodes)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    visit(value, 0, &mut 0)
}

/// Strict JSON to RFC 8785, with ECMAScript-compatible binary64 number semantics.
///
/// # Errors
/// Returns `E_JSON` for malformed JSON, duplicate keys, invalid Unicode or non-finite
/// numbers, and `E_LIMIT` when the JSON byte, depth or node budget is exceeded.
pub fn canonical_json(text: &str) -> Result<String> {
    canonical_value(&parse_strict(text)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Style;
    use serde::Deserialize;

    #[test]
    fn numbers_keep_binary64_semantics_and_count_as_one_node() {
        for (text, canonical) in [
            ("0.5", "0.5"),
            ("1.0", "1"),
            ("1e3", "1000"),
            ("18446744073709551616", "18446744073709552000"),
        ] {
            let nodes = Cell::new(0);
            let mut deserializer = serde_json::Deserializer::from_str(text);
            let value = StrictSeed::root(&nodes)
                .deserialize(&mut deserializer)
                .unwrap();
            assert!(value.is_number(), "{text}");
            assert_eq!(nodes.get(), 1, "{text}");
            assert_eq!(canonical_json(text).unwrap(), canonical, "{text}");
        }
        assert_eq!(canonical_json("1e999").unwrap_err().code, "E_JSON");
        let boundary = format!("{}0.5{}", "[".repeat(MAX_DEPTH), "]".repeat(MAX_DEPTH));
        assert!(parse_strict(&boundary).is_ok());
        assert_eq!(
            parse_strict(&format!("[{boundary}]")).unwrap_err().code,
            "E_LIMIT"
        );
    }

    #[test]
    fn literal_private_number_keys_remain_object_fields() {
        let literal = r#"{"$serde_json::private::Number":"0.5"}"#;
        for text in [literal, r#"{"\u0024serde_json::private::Number":"0.5"}"#] {
            assert_eq!(canonical_json(text).unwrap(), literal);
        }
        let numeric_field = r#"{"$serde_json::private::Number":0.5,"x":1}"#;
        assert_eq!(canonical_json(numeric_field).unwrap(), numeric_field);
        for text in [
            r#"{"$serde_json::private::Number":"0.5","$serde_json::private::Number":"1"}"#,
            r#"{"$serde_json::private::Number":"0.5","\u0024serde_json::private::Number":"1"}"#,
        ] {
            assert_eq!(canonical_json(text).unwrap_err().code, "E_JSON");
        }
    }

    #[test]
    fn synthetic_numbers_reject_additional_object_entries() {
        struct TestKey(Option<&'static str>);

        impl<'de> de::IntoDeserializer<'de, de::value::Error> for TestKey {
            type Deserializer = Self;

            fn into_deserializer(self) -> Self {
                self
            }
        }

        impl<'de> de::Deserializer<'de> for TestKey {
            type Error = de::value::Error;

            fn deserialize_any<V: Visitor<'de>>(
                self,
                visitor: V,
            ) -> std::result::Result<V::Value, Self::Error> {
                visitor.visit_borrowed_str(self.0.unwrap_or("$serde_json::private::Number"))
            }

            fn deserialize_enum<V: Visitor<'de>>(
                self,
                name: &'static str,
                variants: &'static [&'static str],
                visitor: V,
            ) -> std::result::Result<V::Value, Self::Error> {
                match self.0 {
                    Some(key) => de::value::StrDeserializer::new(key)
                        .deserialize_enum(name, variants, visitor),
                    None => self.deserialize_any(visitor),
                }
            }

            serde::forward_to_deserialize_any! {
                bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
                bytes byte_buf option unit unit_struct newtype_struct seq tuple
                tuple_struct map struct identifier ignored_any
            }
        }

        for entries in [
            [(TestKey(None), "0.5"), (TestKey(Some("extra")), "value")],
            [(TestKey(Some("extra")), "value"), (TestKey(None), "0.5")],
        ] {
            let nodes = Cell::new(0);
            let map = de::value::MapDeserializer::<_, de::value::Error>::new(entries.into_iter());
            assert!(StrictSeed::root(&nodes).deserialize(map).is_err());
        }
    }

    #[test]
    fn serde_styles_preserve_decimals_and_opaque_private_keys() {
        let text = r#"{"version":"3.0","renderer":{"type":"gray","bidx":[1]},"opacity":0.5,"extensions":["https://example.test/opaque/v1/schema.json"],"vendor":{"$serde_json::private::Number":"0.5"}}"#;
        let style = Style::from_json(text).unwrap();
        assert_eq!(style.as_value()["opacity"].as_f64(), Some(0.5));
        assert_eq!(
            style.as_value()["vendor"]["$serde_json::private::Number"],
            "0.5"
        );
        for decoded in [
            serde_json::from_str::<Style>(text).unwrap(),
            serde_json::from_slice::<Style>(text.as_bytes()).unwrap(),
            serde_json::from_reader::<_, Style>(text.as_bytes()).unwrap(),
            serde_json::from_value::<Style>(style.as_value().clone()).unwrap(),
            Style::deserialize(style.as_value()).unwrap(),
            Style::from_value(style.as_value().clone()).unwrap(),
        ] {
            assert_eq!(decoded, style);
        }
    }
}
