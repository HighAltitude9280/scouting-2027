//! CSV export and import with the schema keys as header (same as the paper template).

use serde::Serialize;
use serde_json::{Map, Value};

use crate::codec::CodecError;
use crate::records::{new_match_record, MatchRecord, PitRecord};
use crate::schema::{schema, schema_version, Field};

fn num(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

fn plain(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::Bool(b) => if *b { "1" } else { "0" }.to_string(),
        Value::Number(n) => num(n.as_f64().unwrap_or(0.0)),
        Value::String(s) => s.clone(),
        Value::Array(xs) => xs.iter().map(plain).collect::<Vec<_>>().join(";"),
        Value::Object(_) => v.to_string(),
    }
}

fn cell(v: &Value) -> String {
    let s = plain(v);
    if s.contains(['"', ',', '\r', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

fn to_csv<T: Serialize>(fields: &[Field], rows: &[T]) -> String {
    let mut out = fields.iter().map(|f| f.key.as_str()).collect::<Vec<_>>().join(",");
    out.push_str("\r\n");
    for r in rows {
        let v = serde_json::to_value(r).expect("record serializes");
        let line = fields.iter().map(|f| cell(v.get(&f.key).unwrap_or(&Value::Null))).collect::<Vec<_>>().join(",");
        out.push_str(&line);
        out.push_str("\r\n");
    }
    out
}

pub fn matches_to_csv(rows: &[MatchRecord]) -> String {
    to_csv(&schema().match_fields, rows)
}

pub fn pits_to_csv(rows: &[PitRecord]) -> String {
    to_csv(&schema().pit_fields, rows)
}

/// RFC 4180-ish parser (quotes, escaped quotes, CRLF or LF). Blank rows are dropped.
pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut it = text.chars().peekable();
    while let Some(c) = it.next() {
        if quoted {
            if c == '"' && it.peek() == Some(&'"') {
                field.push('"');
                it.next();
            } else if c == '"' {
                quoted = false;
            } else {
                field.push(c);
            }
        } else if c == '"' {
            quoted = true;
        } else if c == ',' {
            row.push(std::mem::take(&mut field));
        } else if c == '\n' || c == '\r' {
            if c == '\r' && it.peek() == Some(&'\n') {
                it.next();
            }
            row.push(std::mem::take(&mut field));
            rows.push(std::mem::take(&mut row));
        } else {
            field.push(c);
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows.into_iter().filter(|r| r.iter().any(|x| !x.trim().is_empty())).collect()
}

fn parse_value(f: &Field, raw: &str) -> Value {
    let s = raw.trim();
    let list = |numeric: bool| -> Value {
        if s.is_empty() {
            return Value::Array(vec![]);
        }
        let parts = s.split(';').map(str::trim);
        if numeric {
            Value::Array(parts.filter_map(|x| x.parse::<f64>().ok()).filter(|x| x.is_finite()).map(Value::from).collect())
        } else {
            Value::Array(parts.filter(|x| !x.is_empty()).map(Value::from).collect())
        }
    };
    match f.kind.as_str() {
        "int" | "int_range" | "float" => {
            if s.is_empty() {
                Value::Null
            } else {
                match s.parse::<f64>() {
                    Ok(n) if f.kind != "float" && n.fract() == 0.0 && n >= 0.0 => Value::from(n as u64),
                    Ok(n) => Value::from(n),
                    Err(_) => Value::Null,
                }
            }
        }
        "bool" => {
            if s.is_empty() {
                Value::Null
            } else {
                Value::Bool(["1", "true", "si", "sí", "yes"].contains(&s.to_lowercase().as_str()))
            }
        }
        "int_list" => {
            let Value::Array(xs) = list(true) else { unreachable!() };
            Value::Array(xs.into_iter().map(|x| x.as_f64().filter(|n| n.fract() == 0.0 && *n >= 0.0).map_or(x.clone(), |n| Value::from(n as u64))).collect())
        }
        "float_list" => list(true),
        "string_list" | "multi_enum" => list(false),
        "tile" => if s.is_empty() { Value::Null } else { Value::from(s.to_uppercase()) },
        "enum" => if s.is_empty() { Value::Null } else { Value::from(s) },
        _ => Value::from(raw),
    }
}

/// Imports match rows from a CSV with our header (app export or paper template).
/// `make_id` is called for each row without a `record_id`.
pub fn matches_from_csv(text: &str, mut make_id: impl FnMut() -> String, now_ms: f64) -> Result<Vec<MatchRecord>, CodecError> {
    let rows = parse_csv(text);
    let fields = &schema().match_fields;
    let header = match rows.first() {
        Some(h) if fields.iter().all(|f| h.contains(&f.key)) => h.clone(),
        _ => return Err(CodecError("El encabezado del CSV no coincide con la plantilla de scouting".into())),
    };
    let col = |key: &str| header.iter().position(|h| h == key);
    let mut out = Vec::new();
    for (n, cells) in rows.iter().skip(1).enumerate() {
        let get = |key: &str| col(key).and_then(|i| cells.get(i)).map(String::as_str).unwrap_or("");
        let id = get("record_id").trim().to_string();
        let base = new_match_record("", "", if id.is_empty() { make_id() } else { id }, now_ms);
        let mut obj: Map<String, Value> = match serde_json::to_value(base).expect("record serializes") {
            Value::Object(m) => m,
            _ => unreachable!(),
        };
        for f in fields {
            if f.key == "record_id" || f.key == "schema_version" {
                continue;
            }
            let v = parse_value(f, get(&f.key));
            // Empty counters stay 0 (the template leaves them blank when nothing happened).
            if v.is_null() && obj.get(&f.key).is_some_and(Value::is_number) {
                continue;
            }
            obj.insert(f.key.clone(), v);
        }
        obj.insert("schema_version".into(), Value::from(schema_version()));
        let r = serde_json::from_value(Value::Object(obj))
            .map_err(|e| CodecError(format!("Renglón {} del CSV inválido: {e}", n + 2)))?;
        out.push(r);
    }
    Ok(out)
}
