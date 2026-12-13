use super::super::codec::json_error_to_io;
use super::{
    POSITION, SIZE, TARGET,
    Value::{self, *},
    dimensions, target,
};
use serde::de::{DeserializeSeed, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use std::{borrow::Cow, fmt, io};

pub(super) fn read(bytes: &[u8], kind: Kind<'_>, verify: &mut bool) -> io::Result<Value> {
    let mut d = serde_json::Deserializer::from_slice(bytes);
    let value = Read(kind, verify)
        .deserialize(&mut d)
        .map_err(json_error_to_io)?;
    d.end().map_err(json_error_to_io)?;
    Ok(value)
}
// JSON 문법은 serde_json에 맡기고 대상 목록은 한 항목씩 읽어 설정에 바로 추가
pub(super) enum Kind<'a> {
    Record(&'static [&'static str], &'a mut [Value]),
    Rows,
    Variant,
    Scalar,
    Validate,
}

struct Read<'a>(Kind<'a>, &'a mut bool);

impl<'de> DeserializeSeed<'de> for Read<'_> {
    type Value = Value;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        d.deserialize_any(self)
    }
}

#[derive(serde::Deserialize)]
struct Key<'a>(#[serde(borrow)] Cow<'a, str>);

impl<'de> Visitor<'de> for Read<'_> {
    type Value = Value;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a settings value")
    }
    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Null)
    }
    fn visit_bool<E>(self, b: bool) -> Result<Value, E> {
        Ok(Bool(b))
    }
    fn visit_u64<E>(self, n: u64) -> Result<Value, E> {
        Ok(Unsigned(n))
    }
    fn visit_i64<E>(self, n: i64) -> Result<Value, E> {
        Ok(Signed(n))
    }
    fn visit_f64<E>(self, _: f64) -> Result<Value, E> {
        Ok(Float)
    }
    fn visit_str<E>(self, s: &str) -> Result<Value, E> {
        Ok(if matches!(self.0, Kind::Validate) {
            Missing
        } else {
            Text(s.into())
        })
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Value, M::Error> {
        let verify = self.1;
        match self.0 {
            Kind::Validate => {
                while map.next_key::<Key>()?.is_some() {
                    map.next_value_seed(Read(Kind::Validate, verify))?;
                }
                Ok(Object)
            }
            Kind::Variant => {
                // Serde는 값 없는 열거형을 문자열이나 {"dark":null} 같은 객체로 읽을 수 있음
                let Some(Key(tag)) = map.next_key()? else {
                    return Ok(Object);
                };
                let mut value = map.next_value_seed(Read(Kind::Scalar, verify))?;
                let mut one_key = true;
                while let Some(Key(key)) = map.next_key()? {
                    *verify = true;
                    one_key &= key == tag;
                    value = map.next_value_seed(Read(Kind::Scalar, verify))?;
                }
                if one_key && matches!(value, Null) {
                    Ok(Variant(tag.as_ref().into()))
                } else {
                    Ok(Object)
                }
            }
            Kind::Record(fields, values) => {
                while let Some(Key(key)) = map.next_key()? {
                    let Some(i) = fields.iter().position(|f| *f == key) else {
                        map.next_value::<IgnoredAny>()?;
                        continue;
                    };
                    *verify |= !matches!(values[i], Missing);
                    values[i] = read_field(&mut map, fields[i], verify)?;
                }
                Ok(Parsed { array: false })
            }
            _ => {
                while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                Ok(Object)
            }
        }
    }

    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<Value, S::Error> {
        if matches!(self.0, Kind::Validate) {
            while seq
                .next_element_seed(Read(Kind::Validate, self.1))?
                .is_some()
            {}
            return Ok(Array);
        }
        if matches!(self.0, Kind::Rows) {
            let mut rows = Vec::new();
            loop {
                let mut fields = [const { Missing }; TARGET.len()];
                let Some(v) =
                    seq.next_element_seed(Read(Kind::Record(TARGET, &mut fields), self.1))?
                else {
                    break;
                };
                let result = match v {
                    Parsed { array } => target(fields, array, rows.len()),
                    other => Err(other.invalid(
                        format_args!("targets[{}]", rows.len()),
                        "a registered app object",
                    )),
                };
                match result {
                    Ok(row) => rows.push(row),
                    Err(e) => {
                        while seq.next_element::<IgnoredAny>()?.is_some() {}
                        return Ok(Invalid(e));
                    }
                }
            }
            return Ok(Rows(rows));
        }
        if let Kind::Record(_, values) = self.0 {
            for v in values {
                *v = seq
                    .next_element_seed(Read(Kind::Scalar, self.1))?
                    .unwrap_or_default();
            }
            if seq.next_element::<IgnoredAny>()?.is_none() {
                return Ok(Parsed { array: true });
            }
        }
        while seq.next_element::<IgnoredAny>()?.is_some() {}
        Ok(Array)
    }
}

fn read_field<'de, M: MapAccess<'de>>(
    map: &mut M,
    key: &str,
    verify: &mut bool,
) -> Result<Value, M::Error> {
    let keys = match key {
        "window_position" => POSITION,
        "window_size" => SIZE,
        "targets" => return map.next_value_seed(Read(Kind::Rows, verify)),
        "language" | "theme" => return map.next_value_seed(Read(Kind::Variant, verify)),
        _ => return map.next_value_seed(Read(Kind::Scalar, verify)),
    };
    let mut pair = [const { Missing }; 2];
    let value = map.next_value_seed(Read(Kind::Record(keys, &mut pair), verify))?;
    Ok(match value {
        Parsed { array } => dimensions(&pair, key, keys, array),
        other => other,
    })
}
