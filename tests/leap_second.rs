// draft-pidlisnyi-aps-04 section 4.3 rejects the second value 60 wherever it
// appears. Before this test, the `time` crate read a month-end 23:59:60 as
// 23:59:59.999999999, so passport and delegation evaluation times accepted it
// and the legacy action_ref hashed 23:59:60 the same as 23:59:59.

use agent_passport::action_ref::compute_action_ref_scopes;
use agent_passport::delegation::verify_delegation;
use agent_passport::legacy_canonical::normalize_timestamp;
use agent_passport::passport::{verify_passport, PassportInputError, PassportVerifyOptions};
use serde_json::json;

const LEAP: [&str; 3] = [
    "2016-12-31T23:59:60.000Z",
    "2016-12-31T23:59:60Z",
    "2026-06-30T23:59:60.500+00:00",
];

#[test]
fn normalize_timestamp_rejects_second_60() {
    for ts in LEAP {
        assert!(normalize_timestamp(ts).is_err(), "{ts}");
    }
    assert_eq!(
        normalize_timestamp("2016-12-31T23:59:59.999Z").unwrap(),
        "2016-12-31T23:59:59Z"
    );
}

#[test]
fn legacy_action_ref_no_longer_folds_second_60_into_59() {
    let scopes = vec!["commerce:write".to_string()];
    for ts in LEAP {
        assert!(
            compute_action_ref_scopes("agent", "commerce_preflight", &scopes, ts).is_err(),
            "{ts}"
        );
    }
    assert!(compute_action_ref_scopes(
        "agent",
        "commerce_preflight",
        &scopes,
        "2016-12-31T23:59:59.000Z"
    )
    .is_ok());
}

#[test]
fn delegation_evaluation_time_rejects_second_60() {
    for ts in LEAP {
        assert!(verify_delegation(&json!({}), ts).is_err(), "{ts}");
    }
    assert!(verify_delegation(&json!({}), "2016-12-31T23:59:59.999Z").is_ok());
}

#[test]
fn passport_evaluation_time_rejects_second_60() {
    let trusted: Vec<String> = Vec::new();
    for ts in LEAP {
        let options = PassportVerifyOptions {
            trusted_issuers: &trusted,
            allow_self_signed: false,
            evaluation_time: ts,
            allowed_clock_skew_ms: 0,
        };
        assert!(
            matches!(
                verify_passport(&json!({}), &options),
                Err(PassportInputError::InvalidEvaluationTime)
            ),
            "{ts}"
        );
    }
}

#[test]
fn a_space_separator_is_refused_so_second_60_cannot_pass() {
    let scopes = vec!["commerce:write".to_string()];
    for ts in [
        "2016-12-31 23:59:60Z",
        "2016-12-31 23:59:60.123456789Z",
        "2016-12-31 23:59:59Z",
        "2016-12-31_23:59:59Z",
    ] {
        assert!(normalize_timestamp(ts).is_err(), "{ts}");
        assert!(
            compute_action_ref_scopes("agent", "commerce_preflight", &scopes, ts).is_err(),
            "{ts}"
        );
        assert!(verify_delegation(&json!({}), ts).is_err(), "{ts}");
    }
    assert_eq!(
        normalize_timestamp("2016-12-31t23:59:59Z").unwrap(),
        "2016-12-31T23:59:59Z"
    );
}
