//! Every write is an operation: an atomic batch of entity changes with an intent
//! label (D25). See docs/architecture/operations.md.

use std::ops::Range;
use std::str::FromStr;

use jiff::SignedDuration;
use jiff::civil::{Date, DateTime, Time};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use uuid::Uuid;

use crate::hlc::Hlc;
use crate::schema::{Entity, FieldSpec, FieldType};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Operation {
    pub id: String,
    /// The library every change belongs to (D54).
    pub library: String,
    pub hlc: Hlc,
    /// What the user meant, e.g. `book.add`. Informative only: permissions and
    /// merging look at the changes, never at the label.
    pub intent: String,
    pub changes: Vec<Change>,
    /// The latest operation of the same device in the same library when this one was
    /// made, or `None` for the first (D87). The key is required, so a missing one
    /// cannot pass for "no previous".
    #[serde(deserialize_with = "required")]
    pub previous: Option<String>,
    /// Ed25519 signature of the author device over the rest of the operation
    /// (D56, see `signature`). Operations from before phase 5 have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
}

/// `Option` fields default to `None` when the key is missing; with a custom
/// deserializer serde reports the missing key instead.
fn required<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Change {
    pub entity: Entity,
    pub id: String,
    pub action: Action,
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub fields: Map<String, Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Create,
    Update,
    Delete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationErrorCode {
    InvalidId,
    InvalidLibrary,
    InvalidPrevious,
    InvalidIntent,
    NoChanges,
    OtherLibrary,
    OtherDevice,
    UnknownField,
    MissingField,
    NullRequired,
    WrongType,
    EmptyUpdate,
    FieldsOnDelete,
    WrongId,
    Undeletable,
    /// `trashed_at` and `trashed_by` go together: both set, or both null (D105).
    TrashPair,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[error("invalid operation: {code:?} (change {change:?}, field {field:?})")]
pub struct OperationError {
    pub code: OperationErrorCode,
    /// Index of the offending change, if the problem is inside one.
    pub change: Option<usize>,
    pub field: Option<String>,
}

impl OperationError {
    fn new(code: OperationErrorCode) -> Self {
        Self {
            code,
            change: None,
            field: None,
        }
    }
}

impl Change {
    pub fn create(entity: Entity, id: impl Into<String>, fields: Value) -> Self {
        Self::with_fields(entity, id, Action::Create, fields)
    }

    pub fn update(entity: Entity, id: impl Into<String>, fields: Value) -> Self {
        Self::with_fields(entity, id, Action::Update, fields)
    }

    pub fn delete(entity: Entity, id: impl Into<String>) -> Self {
        Self {
            entity,
            id: id.into(),
            action: Action::Delete,
            fields: Map::new(),
        }
    }

    /// `fields` must be a JSON object; anything else becomes an empty set of fields.
    fn with_fields(entity: Entity, id: impl Into<String>, action: Action, fields: Value) -> Self {
        let fields = match fields {
            Value::Object(map) => map,
            _ => Map::new(),
        };
        Self {
            entity,
            id: id.into(),
            action,
            fields,
        }
    }

    /// `library` is the operation's own: the only library a change may touch.
    /// `device` is its author, the only device that may register itself.
    fn validate(&self, library: &str, device: &str) -> Result<(), OperationError> {
        use OperationErrorCode::*;
        let fail = |code, field: Option<&str>| OperationError {
            code,
            change: None,
            field: field.map(str::to_owned),
        };

        if Uuid::parse_str(&self.id).is_err() {
            return Err(fail(InvalidId, None));
        }
        // A device is a UUID in lowercase and nothing else, so one id cannot be written two ways (SEG-029).
        if self.entity == Entity::Device && !crate::hlc::is_device_id(&self.id) {
            return Err(fail(InvalidId, None));
        }
        if self.entity == Entity::Library && self.id != library {
            return Err(fail(OtherLibrary, None));
        }
        // A device registers its own key, signing with it: that proves it holds it.
        if self.entity == Entity::Device && self.action == Action::Create && self.id != device {
            return Err(fail(OtherDevice, None));
        }

        match self.action {
            Action::Delete if !self.fields.is_empty() => return Err(fail(FieldsOnDelete, None)),
            // A tombstone on a mark's derived id would block its person for good (D68).
            Action::Delete if self.entity == Entity::Mark => return Err(fail(Undeletable, None)),
            Action::Update if self.fields.is_empty() => return Err(fail(EmptyUpdate, None)),
            _ => {}
        }

        for (name, value) in &self.fields {
            let spec = self
                .entity
                .field(name)
                .ok_or_else(|| fail(UnknownField, Some(name)))?;
            if value.is_null() {
                if spec.required {
                    return Err(fail(NullRequired, Some(name)));
                }
            } else if !matches_type(spec, value) {
                return Err(fail(WrongType, Some(name)));
            }
        }

        if self.action == Action::Create
            && let Some(missing) = self
                .entity
                .fields()
                .iter()
                .find(|spec| spec.required && !self.fields.contains_key(spec.name))
        {
            return Err(fail(MissingField, Some(missing.name)));
        }

        // In the trash or not, never half: a date with nobody, or somebody with no date (D105).
        if crate::schema::TRASHABLE.contains(&self.entity) {
            let at = self.fields.get("trashed_at");
            let by = self.fields.get("trashed_by");
            if at.is_some() || by.is_some() {
                let set = |value: Option<&Value>| value.is_some_and(|v| !v.is_null());
                if at.is_none() || by.is_none() || set(at) != set(by) {
                    return Err(fail(TrashPair, None));
                }
            }
        }

        // A person's mark on a work has one id, derived from both (D68), so the same
        // person marking the same work on two devices writes the same row.
        if self.entity == Entity::Mark {
            let member = self.fields.get("member_id").and_then(Value::as_str);
            let work = self.fields.get("work_id").and_then(Value::as_str);
            if member.is_some() || work.is_some() {
                let derived = member
                    .zip(work)
                    .map(|(member, work)| crate::mark::mark_id(member, work));
                if derived != Some(self.id.to_lowercase()) {
                    return Err(fail(WrongId, None));
                }
            }
        }
        Ok(())
    }
}

fn matches_type(spec: &FieldSpec, value: &Value) -> bool {
    match spec.field_type {
        // No NUL: PostgreSQL's JSONB cannot hold it, so the cloud would refuse what the app accepted.
        FieldType::Text => value.as_str().is_some_and(|s| !s.contains('\0')),
        FieldType::Integer => value.is_i64(),
        FieldType::Date => value.as_str().is_some_and(|s| parse_date(s).is_some()),
        FieldType::Timestamp => value.as_str().is_some_and(is_timestamp),
        FieldType::OneOf(allowed) => value.as_str().is_some_and(|s| allowed.contains(&s)),
        FieldType::Boolean => value.is_boolean(),
        FieldType::Rating => value.as_i64().is_some_and(|n| (1..=5).contains(&n)),
        FieldType::Count => value.as_i64().is_some_and(|n| n >= 1),
        FieldType::Isbn13 => value
            .as_str()
            .is_some_and(|s| s.len() == 13 && s.bytes().all(|b| b.is_ascii_digit())),
        FieldType::Ref(_) => value.as_str().is_some_and(|s| Uuid::parse_str(s).is_ok()),
        FieldType::DeviceId => value.as_str().is_some_and(crate::hlc::is_device_id),
        FieldType::DeviceIdOrEmpty => value
            .as_str()
            .is_some_and(|s| s.is_empty() || crate::hlc::is_device_id(s)),
    }
}

impl Operation {
    /// Structural checks shared by every client and the server. Whether referenced
    /// rows exist, or whether the author may make these changes, is checked when applying.
    pub fn validate(&self) -> Result<(), OperationError> {
        if Uuid::parse_str(&self.id).is_err() {
            return Err(OperationError::new(OperationErrorCode::InvalidId));
        }
        if Uuid::parse_str(&self.library).is_err() {
            return Err(OperationError::new(OperationErrorCode::InvalidLibrary));
        }
        if let Some(previous) = &self.previous
            && (Uuid::parse_str(previous).is_err() || *previous == self.id)
        {
            return Err(OperationError::new(OperationErrorCode::InvalidPrevious));
        }
        if !is_valid_intent(&self.intent) {
            return Err(OperationError::new(OperationErrorCode::InvalidIntent));
        }
        if self.changes.is_empty() {
            return Err(OperationError::new(OperationErrorCode::NoChanges));
        }
        for (index, change) in self.changes.iter().enumerate() {
            change
                .validate(&self.library, &self.hlc.device)
                .map_err(|error| OperationError {
                    change: Some(index),
                    ..error
                })?;
        }
        Ok(())
    }
}

/// `YYYY-MM-DDTHH:MM:SS.mmmZ` and a moment that exists: one writing per moment, so two devices compare it as text.
fn is_timestamp(text: &str) -> bool {
    timestamp_millis(text).is_some()
}

/// The first moment an `hlc` counts from.
const EPOCH: DateTime = DateTime::constant(1970, 1, 1, 0, 0, 0, 0);

/// The one writing of a moment (D105), from milliseconds since 1970, the scale of an `hlc`.
pub fn timestamp_text(millis: u64) -> String {
    let at = i64::try_from(millis)
        .ok()
        .and_then(|millis| EPOCH.checked_add(SignedDuration::from_millis(millis)).ok())
        .unwrap_or(EPOCH);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        at.year(),
        at.month(),
        at.day(),
        at.hour(),
        at.minute(),
        at.second(),
        at.millisecond()
    )
}

/// The milliseconds since 1970 of a timestamp written as the spec says (D105), the scale of an `hlc`; `None` for
/// any other writing, or a moment before 1970.
pub fn timestamp_millis(text: &str) -> Option<u64> {
    let bytes = text.as_bytes();
    if bytes.len() != 24
        || !text.is_ascii()
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
        || bytes[19] != b'.'
        || bytes[23] != b'Z'
    {
        return None;
    }
    let time = Time::new(
        digits(text, 11..13)?,
        digits(text, 14..16)?,
        digits(text, 17..19)?,
        digits::<i32>(text, 20..23)? * 1_000_000,
    )
    .ok()?;
    let moment = parse_date(&text[..10])?.to_datetime(time);
    u64::try_from(moment.duration_since(EPOCH).as_millis()).ok()
}

/// A date as the spec writes it, `YYYY-MM-DD` and nothing else, that exists on the calendar from year 1.
pub(crate) fn parse_date(text: &str) -> Option<Date> {
    let bytes = text.as_bytes();
    if bytes.len() != 10 || !text.is_ascii() || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let year = digits(text, 0..4)?;
    if year == 0 {
        return None;
    }
    Date::new(year, digits(text, 5..7)?, digits(text, 8..10)?).ok()
}

/// The number written in `text[range]` with ASCII digits alone (`parse` would also take a `+`).
fn digits<T: FromStr>(text: &str, range: Range<usize>) -> Option<T> {
    let part = text.get(range)?;
    if part.bytes().all(|byte| byte.is_ascii_digit()) {
        part.parse().ok()
    } else {
        None
    }
}

/// Dot-separated lowercase words, such as `book.add` or `copy.lend`.
fn is_valid_intent(intent: &str) -> bool {
    let mut parts = intent.split('.');
    parts.clone().count() >= 2
        && parts.all(|part| {
            !part.is_empty() && part.chars().all(|c| c.is_ascii_lowercase() || c == '_')
        })
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;

    #[derive(Deserialize)]
    struct Case {
        name: String,
        operation: Value,
        expect: Expect,
    }

    #[derive(Deserialize)]
    #[serde(tag = "result", rename_all = "snake_case")]
    enum Expect {
        Valid,
        Invalid {
            code: OperationErrorCode,
            change: Option<usize>,
            field: Option<String>,
        },
    }

    /// Shared with every other implementation of the spec (the PHP server included).
    const CASES: &str = include_str!("../../../spec/conformance/operation-validation.json");

    #[test]
    fn conformance_cases() {
        let cases: Vec<Case> = serde_json::from_str(CASES).expect("conformance file must parse");
        assert!(!cases.is_empty());

        for case in cases {
            let result = serde_json::from_value::<Operation>(case.operation)
                .map_err(|error| format!("does not deserialize: {error}"))
                .and_then(|op| op.validate().map_err(|error| format!("{error:?}")));

            match (case.expect, result) {
                (Expect::Valid, Ok(())) => {}
                (
                    Expect::Invalid {
                        code,
                        change,
                        field,
                    },
                    Err(actual),
                ) => {
                    let expected = format!(
                        "{:?}",
                        OperationError {
                            code,
                            change,
                            field
                        }
                    );
                    assert_eq!(actual, expected, "case: {}", case.name);
                }
                (expected, actual) => panic!(
                    "case '{}': expected {}, got {actual:?}",
                    case.name,
                    match expected {
                        Expect::Valid => "valid",
                        Expect::Invalid { .. } => "invalid",
                    }
                ),
            }
        }
    }

    #[test]
    fn the_previous_key_is_required_even_when_it_is_null() {
        let operation = |previous: Option<Value>| {
            let mut op = json!({
                "id": "01997c7e-0000-7000-8000-000000000001",
                "library": "01997c7e-0000-7000-8000-00000000aaaa",
                "hlc": "0001727222222222-00000000-01997c7e-0000-7000-8000-0000000000ff",
                "intent": "member.add",
                "changes": [{
                    "entity": "member",
                    "id": "01997c7e-0000-7000-8000-000000000002",
                    "action": "create",
                    "fields": { "name": "Tersoal" }
                }]
            });
            if let Some(previous) = previous {
                op["previous"] = previous;
            }
            serde_json::from_value::<Operation>(op)
        };
        assert!(operation(None).is_err(), "no key at all");
        assert!(operation(Some(json!(5))).is_err(), "not a string");
        assert_eq!(operation(Some(Value::Null)).unwrap().previous, None);
    }

    #[test]
    fn serializes_to_the_documented_shape() {
        let op = Operation {
            id: "01997c7e-0000-7000-8000-000000000001".into(),
            library: "01997c7e-0000-7000-8000-00000000aaaa".into(),
            hlc: "0001727222222222-00000000-01997c7e-0000-7000-8000-0000000000ff"
                .parse()
                .unwrap(),
            intent: "member.add".into(),
            changes: vec![Change::create(
                Entity::Member,
                "01997c7e-0000-7000-8000-000000000002",
                json!({ "name": "Tersoal" }),
            )],
            previous: None,
            signature: None,
        };

        assert_eq!(
            serde_json::to_value(&op).unwrap(),
            json!({
                "id": "01997c7e-0000-7000-8000-000000000001",
                "library": "01997c7e-0000-7000-8000-00000000aaaa",
                "hlc": "0001727222222222-00000000-01997c7e-0000-7000-8000-0000000000ff",
                "intent": "member.add",
                "previous": null,
                "changes": [{
                    "entity": "member",
                    "id": "01997c7e-0000-7000-8000-000000000002",
                    "action": "create",
                    "fields": { "name": "Tersoal" }
                }]
            })
        );
    }

    #[test]
    fn a_moment_is_written_one_way_and_read_back() {
        let text = timestamp_text(1_727_222_200_010);
        assert_eq!(text, "2024-09-24T23:56:40.010Z");
        assert_eq!(timestamp_millis(&text), Some(1_727_222_200_010));
        assert_eq!(timestamp_millis("2024-09-24T23:56:40Z"), None);
    }

    #[test]
    fn the_ends_of_the_clock_are_written_and_read_back() {
        let last = 253_402_300_799_999;
        assert_eq!(timestamp_text(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(timestamp_text(last), "9999-12-31T23:59:59.999Z");
        assert_eq!(timestamp_millis(&timestamp_text(last)), Some(last));
        assert_eq!(timestamp_text(last + 1), "1970-01-01T00:00:00.000Z");
        assert_eq!(timestamp_text(u64::MAX), "1970-01-01T00:00:00.000Z");
    }

    #[test]
    fn a_date_reads_back_as_it_was_written() {
        for text in ["0001-01-01", "2024-02-29", "9999-12-31"] {
            assert_eq!(
                parse_date(text).map(|date| date.to_string()).as_deref(),
                Some(text)
            );
        }
        assert_eq!(parse_date("2026-9-4"), None);
    }

    #[test]
    fn an_intent_is_two_or_more_lowercase_words_joined_by_dots() {
        for good in ["book.add", "copy.lend", "a_b.c_d.e"] {
            assert!(is_valid_intent(good), "{good}");
        }
        for bad in [
            "book",
            "",
            "book.",
            ".add",
            "a..b",
            "Book.add",
            "book.Add",
            "book.add!",
        ] {
            assert!(!is_valid_intent(bad), "{bad}");
        }
    }
}
