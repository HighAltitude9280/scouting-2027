//! One input per schema field, driven by the field type in `esquema.json`.
//! Values travel as `serde_json::Value`, so one component serves match and pit records.

use leptos::prelude::*;
use scouting_core::schema::Field;
use serde_json::Value;

const COLS: [&str; 6] = ["A", "B", "C", "D", "E", "F"];

#[component]
pub fn TileGrid(#[prop(into)] value: Signal<Value>, on_change: Callback<Value>, test_id: String) -> impl IntoView {
    let rows = [6, 5, 4, 3, 2, 1].map(|row| {
        let tiles = COLS.map(|c| {
            let id = format!("{c}{row}");
            let id2 = id.clone();
            let id3 = id.clone();
            let is_on = move || value.get().as_str() == Some(id.as_str());
            let is_on2 = is_on.clone();
            let is_on3 = is_on.clone();
            view! {
                <button
                    type="button"
                    class=move || { if is_on() { "tile on" } else { "tile" } }
                    aria-label=format!("Casilla {id2}")
                    aria-pressed=move || is_on2().to_string()
                    on:click=move |_| on_change.run(if is_on3() { Value::Null } else { Value::from(id3.clone()) })
                >
                    {move || if value.get().as_str() == Some(format!("{c}{row}").as_str()) { "●" } else { "" }}
                </button>
            }
        });
        view! { <div class="tile-row"><span class="tile-axis">{row}</span>{tiles.into_iter().collect_view()}</div> }
    });
    view! {
        <div class="tile-grid" data-testid=test_id>
            <div class="tile-row">
                <span class="tile-axis"></span>
                {COLS.map(|c| view! { <span class="tile-axis">{c}</span> }).into_iter().collect_view()}
            </div>
            {rows.into_iter().collect_view()}
            <div class="tile-foot">"↓ mesa de anotación"</div>
        </div>
    }
}

#[component]
pub fn Stepper(#[prop(into)] value: Signal<Value>, on_change: Callback<Value>, label: String, test_id: String) -> impl IntoView {
    let n = move || value.get().as_u64().unwrap_or(0);
    view! {
        <div class="stepper" data-testid=test_id.clone()>
            <button type="button" class="step minus" aria-label=format!("Menos {label}")
                on:click=move |_| on_change.run(Value::from(n().saturating_sub(1)))>"−"</button>
            <span class="step-value" data-testid=format!("{test_id}-value")>{n}</span>
            <button type="button" class="step plus" aria-label=format!("Más {label}")
                on:click=move |_| on_change.run(Value::from(n() + 1))>"+"</button>
        </div>
    }
}

/// Single choice; tapping the selected option clears it.
#[component]
pub fn Choice(options: Vec<(Value, String)>, #[prop(into)] value: Signal<Value>, on_change: Callback<Value>, test_id: String) -> impl IntoView {
    let buttons = options
        .into_iter()
        .map(|(v, label)| {
            let v2 = v.clone();
            let v3 = v.clone();
            view! {
                <button
                    type="button"
                    class=move || { if value.get() == v { "opt on" } else { "opt" } }
                    aria-pressed=move || (value.get() == v2).to_string()
                    on:click=move |_| on_change.run(if value.get_untracked() == v3 { Value::Null } else { v3.clone() })
                >
                    {label}
                </button>
            }
        })
        .collect_view();
    view! { <div class="choice" data-testid=test_id role="group">{buttons}</div> }
}

fn labels(field: &Field) -> Vec<(Value, String)> {
    field
        .values
        .iter()
        .enumerate()
        .map(|(i, v)| (Value::from(v.clone()), field.value_labels.get(i).cloned().unwrap_or_else(|| v.clone())))
        .collect()
}

fn num_or_null(s: &str) -> Value {
    let t = s.trim();
    if t.is_empty() {
        return Value::Null;
    }
    match t.parse::<f64>() {
        Ok(n) if n.fract() == 0.0 && n >= 0.0 => Value::from(n as u64),
        Ok(n) => Value::from(n),
        Err(_) => Value::Null,
    }
}

fn plain(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Number(n) => {
            let f = n.as_f64().unwrap_or(0.0);
            if f.fract() == 0.0 { format!("{}", f as i64) } else { f.to_string() }
        }
        Value::Array(xs) => xs.iter().map(plain).collect::<Vec<_>>().join(";"),
        other => other.to_string(),
    }
}

/// Generic input for one schema field.
#[component]
pub fn FieldInput(field: Field, #[prop(into)] value: Signal<Value>, on_change: Callback<Value>) -> impl IntoView {
    let test_id = format!("f-{}", field.key);
    let kind = field.kind.clone();
    let input = match kind.as_str() {
        "bool" => view! {
            <Choice test_id=test_id.clone() value=value on_change=on_change
                options=vec![(Value::Bool(true), "Sí".into()), (Value::Bool(false), "No".into())] />
        }
        .into_any(),
        "enum" => view! { <Choice test_id=test_id.clone() value=value on_change=on_change options=labels(&field) /> }.into_any(),
        "int_range" => {
            let (lo, hi) = (field.min.unwrap_or(1.0) as u64, field.max.unwrap_or(5.0) as u64);
            let opts = (lo..=hi).map(|n| (Value::from(n), n.to_string())).collect();
            view! { <Choice test_id=test_id.clone() value=value on_change=on_change options=opts /> }.into_any()
        }
        "multi_enum" => {
            let buttons = labels(&field)
                .into_iter()
                .map(|(v, label)| {
                    let has = {
                        let v = v.clone();
                        move || value.get().as_array().is_some_and(|a| a.contains(&v))
                    };
                    let has2 = has.clone();
                    let has3 = has.clone();
                    view! {
                        <button type="button" class=move || { if has() { "opt on" } else { "opt" } } aria-pressed=move || has2().to_string()
                            on:click=move |_| {
                                let mut cur = value.get_untracked().as_array().cloned().unwrap_or_default();
                                if has3() { cur.retain(|x| *x != v) } else { cur.push(v.clone()) }
                                on_change.run(Value::Array(cur));
                            }>
                            {label}
                        </button>
                    }
                })
                .collect_view();
            view! { <div class="choice" data-testid=test_id.clone()>{buttons}</div> }.into_any()
        }
        "int" if field.key == "team_number" => view! {
            <input data-testid=test_id.clone() inputmode="numeric" prop:value=move || plain(&value.get())
                on:input=move |ev| on_change.run(num_or_null(&event_target_value(&ev))) />
        }
        .into_any(),
        "int" => view! { <Stepper test_id=test_id.clone() label=field.label.clone() value=value on_change=on_change /> }.into_any(),
        "tile" => view! { <TileGrid test_id=test_id.clone() value=value on_change=on_change /> }.into_any(),
        "text" => view! {
            <textarea data-testid=test_id.clone() rows="3" prop:value=move || plain(&value.get())
                on:input=move |ev| on_change.run(Value::from(event_target_value(&ev)))></textarea>
        }
        .into_any(),
        "float" => view! {
            <input data-testid=test_id.clone() inputmode="decimal" prop:value=move || plain(&value.get())
                on:input=move |ev| on_change.run(num_or_null(&event_target_value(&ev))) />
        }
        .into_any(),
        "int_list" | "float_list" | "string_list" => {
            let initial = plain(&value.get_untracked());
            let k = kind.clone();
            view! {
                <input data-testid=test_id.clone() placeholder="separados por ;" value=initial
                    on:change=move |ev| {
                        let raw = event_target_value(&ev);
                        let parts = raw.split(';').map(str::trim).filter(|s| !s.is_empty());
                        let out: Vec<Value> = if k == "string_list" {
                            parts.map(Value::from).collect()
                        } else {
                            parts.filter_map(|s| match num_or_null(s) { Value::Null => None, v => Some(v) }).collect()
                        };
                        on_change.run(Value::Array(out));
                    } />
            }
            .into_any()
        }
        _ => view! {
            <input data-testid=test_id.clone() prop:value=move || plain(&value.get())
                on:input=move |ev| on_change.run(Value::from(event_target_value(&ev))) />
        }
        .into_any(),
    };
    let label_id = format!("{test_id}-label");
    let req = field.required.then(|| view! { <span class="req">" *"</span> });
    let body = view! {
        <span class="field-label" id=label_id.clone()>{field.label.clone()}{req}</span>
        {input}
        {field.help.clone().map(|h| view! { <span class="help">{h}</span> })}
    };
    // Only text-like inputs get a <label>: wrapping buttons in one would make a tap on the
    // field name press the first option.
    let is_text = ["text", "float", "int_list", "float_list", "string_list", "string"].contains(&field.kind.as_str()) || field.key == "team_number";
    let class = format!("field type-{} key-{}", field.kind, field.key);
    if is_text {
        view! { <label class=class>{body}</label> }.into_any()
    } else {
        view! { <div class=class role="group" aria-labelledby=label_id>{body}</div> }.into_any()
    }
}
