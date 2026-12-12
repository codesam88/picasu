use rocket::form::error::ErrorKind;
use rocket::form::{DataField, Errors, FromForm, Options, Result, ValueField};

/// An optional boolean query parameter that keeps "absent" and "present but
/// invalid" apart.
///
/// Rocket's `Option<bool>` collapses a present-but-unparseable value into
/// `None`, so `?flag=`, `?flag=yes` and `?flag=1` all silently become the
/// default. This type separates the cases so a malformed value is a 400
/// rather than a silent default. Only `true` and `false` are accepted.
pub enum OptionalBool {
    Value(bool),
    Invalid,
}

#[rocket::async_trait]
impl<'v> FromForm<'v> for OptionalBool {
    type Context = Option<String>;

    fn init(_: Options) -> Self::Context {
        None
    }

    fn push_value(ctxt: &mut Self::Context, field: ValueField<'v>) {
        *ctxt = Some(field.value.to_string());
    }

    async fn push_data(_ctxt: &mut Self::Context, _field: DataField<'v, '_>) {}

    fn finalize(this: Self::Context) -> Result<'v, Self> {
        match this {
            // Absent: `Err` so the surrounding `Option` resolves to `None`.
            None => Err(Errors::from(ErrorKind::Missing)),
            Some(raw) => match raw.as_str() {
                "true" => Ok(OptionalBool::Value(true)),
                "false" => Ok(OptionalBool::Value(false)),
                _ => Ok(OptionalBool::Invalid),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::OptionalBool;
    use rocket::form::FromForm;

    #[test]
    fn absent_valid_and_invalid_are_distinct() {
        assert!(
            OptionalBool::finalize(None).is_err(),
            "absent must stay None"
        );
        assert!(matches!(
            OptionalBool::finalize(Some("true".into())),
            Ok(OptionalBool::Value(true))
        ));
        assert!(matches!(
            OptionalBool::finalize(Some("false".into())),
            Ok(OptionalBool::Value(false))
        ));
        for malformed in ["", "yes", "on", "1", "garbage"] {
            assert!(
                matches!(
                    OptionalBool::finalize(Some(malformed.into())),
                    Ok(OptionalBool::Invalid)
                ),
                "{malformed:?} must be invalid, not a value"
            );
        }
    }
}
