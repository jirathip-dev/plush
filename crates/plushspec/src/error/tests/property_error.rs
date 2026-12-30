use super::*;
use crate::SoftMotion;
use crate::tests::cycles::config;
use crate::tests::fail;
use proptest::prelude::*;

proptest! {
    #![proptest_config(config())]

    #[test]
    fn a_reader_refuses_every_version_but_its_own_by_number(
        version in prop_oneof![0_u32..8, any::<u32>()],
        supported in 0_u32..8,
    ) {
        let text = format!(
            r#"{{"id": "own", "seconds": 1, "grain": 1, "frames": [], "schema_version": {version}}}"#
        );
        let refused = |got: Result<(), PlushSpecError>| match got {
            Err(why @ PlushSpecError::UnsupportedSchemaVersion(own)) => {
                own == version && why.to_string() == format!("unsupported schema version: {own}")
            }
            _ => false,
        };
        let own = SoftMotion::new("own", 1.0, 1.0).map_err(fail)?;
        let own = SoftMotion { schema_version: version, ..own };
        prop_assert_eq!(serde_json::to_string(&own).is_ok(), version == MOTION_SCHEMA_VERSION);
        let written = own.to_json();
        for (got, supported) in [
            (check_schema_version(&text, supported), supported),
            (SoftMotion::from_json_str(&text).map(drop), MOTION_SCHEMA_VERSION),
            (written.map(drop), MOTION_SCHEMA_VERSION),
        ] {
            prop_assert_eq!(got.is_ok(), version == supported);
            prop_assert_eq!(refused(got), version != supported);
        }
    }
}
