include!(concat!(env!("OUT_DIR"), "/example_db_codegen.rs"));

pub use example_db::*;

/// The schema generated with every [`prisma_to_sea_orm_codegen::CodegenOptions`] on.
pub mod with_options {
    include!(concat!(
        env!("OUT_DIR"),
        "/example_db_with_options_codegen.rs"
    ));

    pub use example_db_with_options::*;
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use sea_orm::{ActiveEnum, Iterable};

    use super::with_options::sea_orm_active_enums::{PostStatus, Role, UnknownEnumValue};

    fn assert_copy<T: Copy + Ord + std::hash::Hash>() {}

    #[test]
    fn an_enum_with_value_traits_is_a_copy_value_keyed_by_its_database_name() {
        assert_copy::<Role>();
        assert_copy::<PostStatus>();
        for role in Role::iter() {
            assert_eq!(role.as_str(), role.to_value());
            assert_eq!(role.to_string(), role.to_value());
            assert_eq!(role.as_str().parse::<Role>(), Ok(role));
        }
        assert_eq!(
            "OWNER".parse::<Role>(),
            Err(UnknownEnumValue {
                enum_name: "role",
                value: "OWNER".to_owned(),
            })
        );
        assert_eq!(
            Role::iter().collect::<BTreeSet<_>>().len(),
            Role::iter().count()
        );
    }

    #[test]
    fn an_enum_with_serde_reads_and_writes_its_database_name() {
        for status in PostStatus::iter() {
            let json = serde_json::to_value(status).unwrap();
            assert_eq!(json, serde_json::json!(status.to_value()));
            assert_eq!(serde_json::from_value::<PostStatus>(json).unwrap(), status);
        }
    }
}
