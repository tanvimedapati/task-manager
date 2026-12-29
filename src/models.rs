//! Types exchanged with clients and the database.

use std::fmt;

use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

const MAX_TITLE_CHARS: usize = 200;
const MAX_DESCRIPTION_CHARS: usize = 2_000;

/// The body of `POST /tasks`. Call `validate` before storing it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateTask {
    pub title: String,
    /// Omitted and `null` both mean no description.
    pub description: Option<String>,
    /// May be omitted, but not `null`.
    #[serde(default)]
    pub completed: bool,
}

impl CreateTask {
    /// Checks the rules that the field types cannot express.
    ///
    /// Lengths count Unicode scalar values. Text is stored exactly as sent.
    pub fn validate(&self) -> Result<(), &'static str> {
        validate_title(&self.title)?;
        self.description
            .as_deref()
            .map_or(Ok(()), validate_description)
    }
}

/// The body of `PUT /tasks/{id}`. `None` means the field was omitted and is kept.
///
/// Call `validate` before storing it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateTask {
    #[serde(default, deserialize_with = "present")]
    pub title: Option<String>,
    /// `Some(None)` means `null`, which clears the description.
    #[serde(default, deserialize_with = "present")]
    pub description: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    pub completed: Option<bool>,
}

impl UpdateTask {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.title.is_none() && self.description.is_none() && self.completed.is_none() {
            return Err("at least one of title, description or completed is required");
        }
        self.title.as_deref().map_or(Ok(()), validate_title)?;
        match &self.description {
            Some(Some(description)) => validate_description(description),
            _ => Ok(()),
        }
    }
}

/// Deserializes a field that is in the body. `null` is accepted only if `T` accepts it, whereas
/// a plain `Option` field would silently treat `null` as omitted.
fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

fn validate_title(title: &str) -> Result<(), &'static str> {
    if title.trim().is_empty() {
        return Err("title must not be blank");
    }
    if title.chars().count() > MAX_TITLE_CHARS {
        return Err("title must be at most 200 characters");
    }
    Ok(())
}

fn validate_description(description: &str) -> Result<(), &'static str> {
    if description.chars().count() > MAX_DESCRIPTION_CHARS {
        return Err("description must be at most 2000 characters");
    }
    Ok(())
}

/// A task, as stored and as returned to clients.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub completed: bool,
    #[sqlx(try_from = "i64")]
    pub created_at: Timestamp,
    #[sqlx(try_from = "i64")]
    pub updated_at: Timestamp,
}

/// A UTC time: stored as microseconds since the Unix epoch, sent as RFC 3339.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timestamp(DateTime<Utc>);

/// A stored value outside the range of representable times.
#[derive(Debug)]
pub struct InvalidTimestamp(i64);

impl fmt::Display for InvalidTimestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid timestamp: {} microseconds", self.0)
    }
}

impl std::error::Error for InvalidTimestamp {}

impl TryFrom<i64> for Timestamp {
    type Error = InvalidTimestamp;

    fn try_from(micros: i64) -> Result<Self, Self::Error> {
        DateTime::from_timestamp_micros(micros)
            .map(Self)
            .ok_or(InvalidTimestamp(micros))
    }
}

impl Serialize for Timestamp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0.to_rfc3339_opts(SecondsFormat::Micros, true))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn parse(body: serde_json::Value) -> Result<CreateTask, serde_json::Error> {
        serde_json::from_value(body)
    }

    fn validate(title: &str, description: Option<&str>) -> Result<(), &'static str> {
        CreateTask {
            title: title.to_owned(),
            description: description.map(str::to_owned),
            completed: false,
        }
        .validate()
    }

    #[test]
    fn create_request_applies_defaults() {
        for body in [
            json!({ "title": "a" }),
            json!({ "title": "a", "description": null }),
        ] {
            let request = parse(body).unwrap();
            assert_eq!(request.description, None);
            assert!(!request.completed);
        }
    }

    #[test]
    fn create_request_rejects_bad_shapes() {
        for body in [
            json!({}),
            json!({ "title": null }),
            json!({ "title": "a", "completed": null }),
            json!({ "title": "a", "id": 1 }),
            json!({ "title": "a", "created_at": "x" }),
        ] {
            assert!(parse(body.clone()).is_err(), "{body}");
        }
    }

    #[test]
    fn blank_titles_are_rejected() {
        for title in ["", " ", "\t\r\n", "\u{a0}\u{3000}"] {
            assert_eq!(validate(title, None), Err("title must not be blank"));
        }
        // Zero-width characters are not whitespace (plan.md).
        assert_eq!(validate("\u{200b}", None), Ok(()));
    }

    #[test]
    fn length_limits_are_inclusive_and_count_characters() {
        let title = "é".repeat(200);
        let description = "😀".repeat(2_000);
        assert_eq!(validate(&title, Some(&description)), Ok(()));
        assert!(validate(&format!("{title}é"), None).is_err());
        assert!(validate("a", Some(&format!("{description}😀"))).is_err());
    }

    fn parse_update(body: serde_json::Value) -> Result<UpdateTask, serde_json::Error> {
        serde_json::from_value(body)
    }

    #[test]
    fn update_request_distinguishes_omitted_null_and_value() {
        let omitted = parse_update(json!({})).unwrap();
        assert_eq!(omitted.title, None);
        assert_eq!(omitted.description, None);
        assert_eq!(omitted.completed, None);

        let cleared = parse_update(json!({ "description": null })).unwrap();
        assert_eq!(cleared.description, Some(None));

        let values = json!({ "title": "t", "description": "d", "completed": false });
        let values = parse_update(values).unwrap();
        assert_eq!(values.title.as_deref(), Some("t"));
        assert_eq!(values.description, Some(Some("d".to_owned())));
        assert_eq!(values.completed, Some(false));
    }

    #[test]
    fn update_request_rejects_null_and_unknown_fields() {
        for body in [
            json!({ "title": null }),
            json!({ "completed": null }),
            json!({ "id": 1 }),
            json!({ "updated_at": "x" }),
        ] {
            assert!(parse_update(body.clone()).is_err(), "{body}");
        }
    }

    #[test]
    fn update_validation_applies_the_create_rules() {
        let check = |body| parse_update(body).unwrap().validate();
        assert!(check(json!({})).is_err());
        assert!(check(json!({ "title": " " })).is_err());
        assert!(check(json!({ "title": "é".repeat(201) })).is_err());
        assert!(check(json!({ "description": "😀".repeat(2_001) })).is_err());
        assert_eq!(check(json!({ "description": null })), Ok(()));
        assert_eq!(check(json!({ "title": "é".repeat(200) })), Ok(()));
        assert_eq!(check(json!({ "completed": true })), Ok(()));
    }

    #[test]
    fn task_serializes_as_the_contract_describes() {
        let time = Timestamp::try_from(1_798_532_130_123_456).unwrap();
        let task = Task {
            id: 1,
            title: "Write report".to_owned(),
            description: None,
            completed: false,
            created_at: time,
            updated_at: time,
        };

        assert_eq!(
            serde_json::to_value(task).unwrap(),
            json!({
                "id": 1,
                "title": "Write report",
                "description": null,
                "completed": false,
                "created_at": "2026-12-29T08:15:30.123456Z",
                "updated_at": "2026-12-29T08:15:30.123456Z"
            })
        );
    }

    #[test]
    fn timestamps_always_have_six_fraction_digits() {
        let time = Timestamp::try_from(0).unwrap();
        assert_eq!(
            serde_json::to_value(time).unwrap(),
            json!("1970-01-01T00:00:00.000000Z")
        );
    }

    #[test]
    fn out_of_range_timestamp_is_rejected() {
        assert!(Timestamp::try_from(i64::MAX).is_err());
    }
}
