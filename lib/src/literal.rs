use oxrdf::{vocab::xsd, Dataset, LiteralRef, NamedNodeRef, TermRef};
use oxsdatatypes::{
    Date, DateTime, DayTimeDuration, Duration, GDay, GMonth, GMonthDay, GYear, GYearMonth, Time,
    YearMonthDuration,
};
use std::str::FromStr;

/// Signature of a function telling whether a whitespace-collapsed value is in the lexical space of a datatype.
type LexicalValidator = fn(&str) -> bool;

/// XSD datatypes whose lexical forms are validated, with their validator.
const LEXICAL_VALIDATORS: [(NamedNodeRef<'static>, LexicalValidator); 29] = [
    (xsd::BOOLEAN, is_boolean),
    (xsd::DECIMAL, is_decimal),
    (xsd::FLOAT, is_floating_point),
    (xsd::DOUBLE, is_floating_point),
    (xsd::INTEGER, is_integer),
    (xsd::NON_POSITIVE_INTEGER, is_non_positive_integer),
    (xsd::NEGATIVE_INTEGER, is_negative_integer),
    (xsd::NON_NEGATIVE_INTEGER, is_non_negative_integer),
    (xsd::POSITIVE_INTEGER, is_positive_integer),
    (xsd::LONG, is_long),
    (xsd::INT, is_int),
    (xsd::SHORT, is_short),
    (xsd::BYTE, is_byte),
    (xsd::UNSIGNED_LONG, is_unsigned_long),
    (xsd::UNSIGNED_INT, is_unsigned_int),
    (xsd::UNSIGNED_SHORT, is_unsigned_short),
    (xsd::UNSIGNED_BYTE, is_unsigned_byte),
    (xsd::DATE, parses_as::<Date>),
    (xsd::DATE_TIME, parses_as::<DateTime>),
    (xsd::DATE_TIME_STAMP, is_date_time_stamp),
    (xsd::TIME, parses_as::<Time>),
    (xsd::DURATION, parses_as::<Duration>),
    (xsd::DAY_TIME_DURATION, parses_as::<DayTimeDuration>),
    (xsd::YEAR_MONTH_DURATION, parses_as::<YearMonthDuration>),
    (xsd::G_YEAR, parses_as::<GYear>),
    (xsd::G_YEAR_MONTH, parses_as::<GYearMonth>),
    (xsd::G_MONTH, parses_as::<GMonth>),
    (xsd::G_MONTH_DAY, is_g_month_day),
    (xsd::G_DAY, parses_as::<GDay>),
];

/// Find the first literal of a dataset whose value is not in the lexical space of its XSD datatype.
///
/// Literals with a datatype that is not validated, such as `xsd:string` or custom datatypes, are always accepted.
///
/// # Arguments
///
/// * `dataset` - The dataset whose literals are checked, across all graphs.
///
/// # Returns
///
/// The first ill-typed literal found, or `None` if every typed literal is well formed.
pub fn find_ill_typed_literal(dataset: &Dataset) -> Option<LiteralRef<'_>> {
    dataset.iter().find_map(|quad| match quad.object {
        TermRef::Literal(literal) if !has_valid_lexical_form(literal) => Some(literal),
        _ => None,
    })
}

/// Check whether the value of a literal is in the lexical space of its datatype.
///
/// # Arguments
///
/// * `literal` - The literal to check.
///
/// # Returns
///
/// `false` only if the datatype is validated and the value is not one of its lexical forms.
pub fn has_valid_lexical_form(literal: LiteralRef<'_>) -> bool {
    LEXICAL_VALIDATORS
        .iter()
        .find(|(datatype, _)| *datatype == literal.datatype())
        .is_none_or(|(_, is_valid)| is_valid(collapse_whitespace(literal.value())))
}

/// Remove the leading and trailing XML whitespace that the XSD `collapse` facet ignores.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// The value without leading and trailing spaces, tabs, carriage returns and line feeds.
fn collapse_whitespace(value: &str) -> &str {
    value.trim_matches([' ', '\t', '\r', '\n'])
}

/// Check a value with the parser of an `oxsdatatypes` type.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` if the value parses as `T`.
fn parses_as<T: FromStr>(value: &str) -> bool {
    T::from_str(value).is_ok()
}

/// Check the lexical form of an `xsd:dateTimeStamp`, a `xsd:dateTime` with a mandatory timezone.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` if the value is a valid date time with a timezone.
fn is_date_time_stamp(value: &str) -> bool {
    DateTime::from_str(value).is_ok_and(|date_time| date_time.timezone_offset().is_some())
}

/// Check the lexical form of an `xsd:gMonthDay`.
///
/// `oxsdatatypes` validates the day of month without a year as if February had 28 days, so it rejects
/// `--02-29`, which XSD allows. February 29 is therefore accepted whenever February 28 with the same
/// timezone is.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for a valid month and day, with an optional timezone, such as `--12-25` or `--02-29Z`.
fn is_g_month_day(value: &str) -> bool {
    parses_as::<GMonthDay>(value)
        || value
            .strip_prefix("--02-29")
            .is_some_and(|timezone| parses_as::<GMonthDay>(&format!("--02-28{timezone}")))
}

/// Check the lexical form of an `xsd:boolean`.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for `true`, `false`, `1` and `0`.
fn is_boolean(value: &str) -> bool {
    matches!(value, "true" | "false" | "1" | "0")
}

/// Split an optional leading `+` or `-` sign from a value.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// Whether the value is negative, and the value without its sign.
fn split_sign(value: &str) -> (bool, &str) {
    match value.as_bytes().first() {
        Some(b'-') => (true, &value[1..]),
        Some(b'+') => (false, &value[1..]),
        _ => (false, value),
    }
}

/// Check that a value is a non-empty sequence of ASCII digits.
///
/// # Arguments
///
/// * `value` - The value to check.
///
/// # Returns
///
/// `true` if the value has at least one character and only ASCII digits.
fn is_digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
}

/// Check the lexical form of an unsigned decimal number: digits with at most one `.` and at least one digit.
///
/// # Arguments
///
/// * `value` - The value to check, without sign.
///
/// # Returns
///
/// `true` if the value is an unsigned decimal number.
fn is_unsigned_decimal(value: &str) -> bool {
    match value.split_once('.') {
        Some((integer_part, fraction_part)) => {
            (!integer_part.is_empty() || !fraction_part.is_empty())
                && integer_part.bytes().all(|byte| byte.is_ascii_digit())
                && fraction_part.bytes().all(|byte| byte.is_ascii_digit())
        }
        None => is_digits(value),
    }
}

/// Check the lexical form of an `xsd:decimal`.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for an optionally signed decimal number such as `-1.5`, `.5` or `3.`.
fn is_decimal(value: &str) -> bool {
    is_unsigned_decimal(split_sign(value).1)
}

/// Check the lexical form of an `xsd:float` or `xsd:double`.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for `INF`, `+INF`, `-INF`, `NaN`, or a decimal number with an optional exponent such as `1.5E-3`.
fn is_floating_point(value: &str) -> bool {
    if matches!(value, "INF" | "+INF" | "-INF" | "NaN") {
        return true;
    }
    let (_, unsigned_value) = split_sign(value);
    match unsigned_value.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => {
            is_unsigned_decimal(mantissa) && is_digits(split_sign(exponent).1)
        }
        None => is_unsigned_decimal(unsigned_value),
    }
}

/// Check the lexical form of an `xsd:integer`, whose values are unbounded.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for an optionally signed sequence of digits.
fn is_integer(value: &str) -> bool {
    is_digits(split_sign(value).1)
}

/// Check whether a lexically valid integer is zero.
///
/// # Arguments
///
/// * `value` - A value already checked with [`is_integer`].
///
/// # Returns
///
/// `true` if all digits are `0`.
fn is_zero(value: &str) -> bool {
    split_sign(value).1.bytes().all(|byte| byte == b'0')
}

/// Check whether a lexically valid integer is strictly negative.
///
/// # Arguments
///
/// * `value` - A value already checked with [`is_integer`].
///
/// # Returns
///
/// `true` if the value has a `-` sign and is not zero.
fn is_strictly_negative(value: &str) -> bool {
    split_sign(value).0 && !is_zero(value)
}

/// Check the lexical form of an `xsd:nonPositiveInteger`.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for an integer lower than or equal to zero.
fn is_non_positive_integer(value: &str) -> bool {
    is_integer(value) && (is_zero(value) || is_strictly_negative(value))
}

/// Check the lexical form of an `xsd:negativeInteger`.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for an integer strictly lower than zero.
fn is_negative_integer(value: &str) -> bool {
    is_integer(value) && is_strictly_negative(value)
}

/// Check the lexical form of an `xsd:nonNegativeInteger`.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for an integer greater than or equal to zero.
fn is_non_negative_integer(value: &str) -> bool {
    is_integer(value) && !is_strictly_negative(value)
}

/// Check the lexical form of an `xsd:positiveInteger`.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for an integer strictly greater than zero.
fn is_positive_integer(value: &str) -> bool {
    is_integer(value) && !split_sign(value).0 && !is_zero(value)
}

/// Check that a value is an integer within the given inclusive bounds.
///
/// # Arguments
///
/// * `value` - The literal value.
/// * `min` - The smallest allowed value.
/// * `max` - The largest allowed value.
///
/// # Returns
///
/// `true` if the value is a lexically valid integer between `min` and `max`.
fn is_integer_in_range(value: &str, min: i128, max: i128) -> bool {
    is_integer(value)
        && value
            .parse::<i128>()
            .is_ok_and(|number| (min..=max).contains(&number))
}

/// Check the lexical form of an `xsd:long`.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for an integer fitting in 64 signed bits.
fn is_long(value: &str) -> bool {
    is_integer_in_range(value, i64::MIN.into(), i64::MAX.into())
}

/// Check the lexical form of an `xsd:int`.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for an integer fitting in 32 signed bits.
fn is_int(value: &str) -> bool {
    is_integer_in_range(value, i32::MIN.into(), i32::MAX.into())
}

/// Check the lexical form of an `xsd:short`.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for an integer fitting in 16 signed bits.
fn is_short(value: &str) -> bool {
    is_integer_in_range(value, i16::MIN.into(), i16::MAX.into())
}

/// Check the lexical form of an `xsd:byte`.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for an integer fitting in 8 signed bits.
fn is_byte(value: &str) -> bool {
    is_integer_in_range(value, i8::MIN.into(), i8::MAX.into())
}

/// Check the lexical form of an `xsd:unsignedLong`.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for an integer fitting in 64 unsigned bits.
fn is_unsigned_long(value: &str) -> bool {
    is_integer_in_range(value, 0, u64::MAX.into())
}

/// Check the lexical form of an `xsd:unsignedInt`.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for an integer fitting in 32 unsigned bits.
fn is_unsigned_int(value: &str) -> bool {
    is_integer_in_range(value, 0, u32::MAX.into())
}

/// Check the lexical form of an `xsd:unsignedShort`.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for an integer fitting in 16 unsigned bits.
fn is_unsigned_short(value: &str) -> bool {
    is_integer_in_range(value, 0, u16::MAX.into())
}

/// Check the lexical form of an `xsd:unsignedByte`.
///
/// # Arguments
///
/// * `value` - The literal value.
///
/// # Returns
///
/// `true` for an integer fitting in 8 unsigned bits.
fn is_unsigned_byte(value: &str) -> bool {
    is_integer_in_range(value, 0, u8::MAX.into())
}

#[cfg(test)]
mod tests {
    use super::has_valid_lexical_form;
    use oxrdf::{vocab::xsd, LiteralRef, NamedNodeRef};

    /// Check a value against a datatype through the public entry point.
    ///
    /// # Arguments
    ///
    /// * `value` - The literal value.
    /// * `datatype` - The datatype of the literal.
    ///
    /// # Returns
    ///
    /// `true` if the literal has a valid lexical form.
    fn is_valid(value: &str, datatype: NamedNodeRef<'_>) -> bool {
        has_valid_lexical_form(LiteralRef::new_typed_literal(value, datatype))
    }

    #[test]
    fn rejects_the_test_suite_ill_typed_literals() {
        assert!(!is_valid("two", xsd::INTEGER));
        assert!(!is_valid("of course", xsd::BOOLEAN));
        assert!(!is_valid("3,5", xsd::DOUBLE));
        assert!(!is_valid("1757-02-31", xsd::DATE));
        assert!(!is_valid("25:61:00", xsd::TIME));
    }

    #[test]
    fn accepts_valid_numbers_of_any_size() {
        for value in ["0", "-0", "+42", "007", "123456789012345678901234567890"] {
            assert!(is_valid(value, xsd::INTEGER), "{value}");
        }
        for value in [
            "1.5",
            "-.5",
            "3.",
            "+0.0",
            "1234567890123456789012345678901234567890.5",
        ] {
            assert!(is_valid(value, xsd::DECIMAL), "{value}");
        }
        for value in [
            "1e5", "+1.5E-3", ".5", "INF", "-INF", "+INF", "NaN", " 2.0 ",
        ] {
            assert!(is_valid(value, xsd::DOUBLE), "{value}");
        }
    }

    #[test]
    fn rejects_invalid_numbers() {
        for value in ["", "+", "1.0", "1e3", "١"] {
            assert!(!is_valid(value, xsd::INTEGER), "{value}");
        }
        for value in [".", "1.2.3", "1e3", "1,5"] {
            assert!(!is_valid(value, xsd::DECIMAL), "{value}");
        }
        for value in ["inf", "Infinity", "nan", "1e", "e5", "1.5E+-3"] {
            assert!(!is_valid(value, xsd::DOUBLE), "{value}");
        }
    }

    #[test]
    fn checks_bounded_integer_types() {
        assert!(is_valid("127", xsd::BYTE));
        assert!(!is_valid("128", xsd::BYTE));
        assert!(is_valid("-0", xsd::UNSIGNED_INT));
        assert!(!is_valid("-1", xsd::UNSIGNED_INT));
        assert!(is_valid("18446744073709551615", xsd::UNSIGNED_LONG));
        assert!(!is_valid("18446744073709551616", xsd::UNSIGNED_LONG));
        assert!(is_valid("0", xsd::NON_NEGATIVE_INTEGER));
        assert!(!is_valid("0", xsd::POSITIVE_INTEGER));
        assert!(is_valid(
            "-99999999999999999999999999999999999999999",
            xsd::NEGATIVE_INTEGER
        ));
        assert!(!is_valid("-0", xsd::NEGATIVE_INTEGER));
    }

    #[test]
    fn checks_calendar_types() {
        assert!(is_valid("2024-02-29", xsd::DATE));
        assert!(!is_valid("2023-02-29", xsd::DATE));
        assert!(is_valid("2014-07-24T18:05:11+01:00", xsd::DATE_TIME));
        assert!(is_valid("2014-07-24T18:05:11+01:00", xsd::DATE_TIME_STAMP));
        assert!(!is_valid("2014-07-24T18:05:11", xsd::DATE_TIME_STAMP));
        assert!(is_valid("24:00:00", xsd::TIME));
        assert!(!is_valid("P", xsd::DURATION));
    }

    #[test]
    fn checks_g_month_day() {
        for value in [
            "--12-25",
            "--02-28",
            "--02-29",
            "--02-29Z",
            "--02-29+01:00",
            "--04-30",
        ] {
            assert!(is_valid(value, xsd::G_MONTH_DAY), "{value}");
        }
        for value in [
            "--02-30",
            "--04-31",
            "--13-01",
            "--00-10",
            "--02-29+25:00",
            "--02-29x",
            "02-29",
        ] {
            assert!(!is_valid(value, xsd::G_MONTH_DAY), "{value}");
        }
    }

    #[test]
    fn accepts_strings_and_unknown_datatypes() {
        assert!(is_valid("anything at all", xsd::STRING));
        assert!(is_valid(
            "not a number",
            NamedNodeRef::new_unchecked("http://example.org/custom")
        ));
        assert!(has_valid_lexical_form(LiteralRef::new_simple_literal(
            "two"
        )));
        assert!(has_valid_lexical_form(
            LiteralRef::new_language_tagged_literal_unchecked("two", "en")
        ));
    }
}
