use ardia_state::groups::TabGroup;
use serde_json::{Value, json};

const FIELDS: [&str; 15] = [
    "id", "windowId", "profileId", "tabIds", "name", "icon", "color", "collapsed", "pinned",
    "createdAt", "autoUngroup", "pinnedOpenerId", "pinKey", "parentId", "shownTabIds",
];

fn candidates() -> Vec<Value> {
    vec![
        Value::Null,
        json!(0),
        json!(-1),
        json!(""),
        json!("x"),
        json!(true),
        json!([]),
        json!([1]),
        json!({}),
    ]
}

fn base() -> Value {
    json!({"id": "g", "windowId": "w", "profileId": "p", "tabIds": ["t"]})
}

fn check(row: &Value) {
    if TabGroup::row_is_valid(row) {
        let parsed: TabGroup = serde_json::from_value(row.clone())
            .unwrap_or_else(|e| panic!("row_is_valid accepted {row} but it does not parse: {e}"));
        assert_eq!(parsed.id.as_str(), row["id"].as_str().unwrap());
    }
}

#[test]
fn a_row_the_validator_accepts_parses_as_a_group_for_single_field_changes() {
    for field in FIELDS {
        for value in candidates() {
            let mut row = base();
            row[field] = value;
            check(&row);
        }
    }
}

#[test]
fn a_row_the_validator_accepts_parses_as_a_group_for_pairs_of_field_changes() {
    let changes: Vec<(&str, Value)> = FIELDS
        .iter()
        .flat_map(|f| candidates().into_iter().map(move |v| (*f, v)))
        .collect();
    for (f1, v1) in &changes {
        for (f2, v2) in &changes {
            let mut row = base();
            row[*f1] = v1.clone();
            row[*f2] = v2.clone();
            check(&row);
        }
    }
}
