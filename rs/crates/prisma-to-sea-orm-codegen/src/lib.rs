use std::io::Read;

mod codegen;
pub mod prisma_dmmf;

/// What the generated code adds beyond the entities. The default adds nothing, so its output is
/// the same as [`prisma_to_sea_orm_codegen`]'s.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CodegenOptions {
    /// Generate each Prisma enum as a value type: derive `Copy`, `PartialOrd`, `Ord` and `Hash`,
    /// and give it `as_str`, `Display` and `FromStr` by its database name (`FromStr`'s error is the
    /// generated `UnknownEnumValue`). Index lookups then take an enum field by value.
    pub enum_value_traits: bool,
    /// Derive serde `Serialize` and `Deserialize` on each Prisma enum, by its database name. The
    /// generated code then needs the `serde` crate with its `derive` feature.
    pub enum_serde: bool,
}

pub fn prisma_to_sea_orm_codegen(
    prisma_dmmf_datamodel: prisma_dmmf::Datamodel,
    module_name: impl AsRef<str>,
    schema_name: impl AsRef<str>,
) -> anyhow::Result<String> {
    prisma_to_sea_orm_codegen_with_options(
        prisma_dmmf_datamodel,
        module_name,
        schema_name,
        &CodegenOptions::default(),
    )
}

/// [`prisma_to_sea_orm_codegen`] with [`CodegenOptions`].
pub fn prisma_to_sea_orm_codegen_with_options(
    prisma_dmmf_datamodel: prisma_dmmf::Datamodel,
    module_name: impl AsRef<str>,
    schema_name: impl AsRef<str>,
    options: &CodegenOptions,
) -> anyhow::Result<String> {
    if !prisma_dmmf_datamodel.types.is_empty() {
        return Err(anyhow::anyhow!("Prisma composite types are unsupported."));
    }

    let tokens = codegen::module(&prisma_dmmf_datamodel, module_name, schema_name, options);
    let item: syn::Item = syn::parse2(tokens)?;
    let file = syn::File {
        shebang: None,
        attrs: vec![],
        items: vec![item],
    };

    Ok(prettyplease::unparse(&file))
}

pub fn parse_prisma_dmmf_datamodel(
    prisma_dmmf_datamodel_json: impl Read,
) -> anyhow::Result<prisma_dmmf::Datamodel> {
    Ok(serde_json::from_reader(prisma_dmmf_datamodel_json)?)
}
