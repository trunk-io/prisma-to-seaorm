use std::{env, fs, path::Path};

use prisma_to_sea_orm_codegen::{
    CodegenOptions, parse_prisma_dmmf_datamodel, prisma_to_sea_orm_codegen,
    prisma_to_sea_orm_codegen_with_options,
};

pub fn main() {
    println!("cargo::rerun-if-changed=build.rs");

    const SCHEMA_JSON: &[u8] = include_bytes!("./schema.json");
    println!("cargo::rerun-if-changed=schema.json");

    let out_dir = env::var("OUT_DIR").unwrap();

    let prisma_dmmf_datamodel = parse_prisma_dmmf_datamodel(SCHEMA_JSON).unwrap();
    let sea_orm_codegen =
        prisma_to_sea_orm_codegen(prisma_dmmf_datamodel, "example_db", "public").unwrap();
    fs::write(
        Path::new(&out_dir).join("example_db_codegen.rs"),
        sea_orm_codegen,
    )
    .unwrap();

    // The same schema with every option on, so the options' output is compiled and tested too.
    let prisma_dmmf_datamodel = parse_prisma_dmmf_datamodel(SCHEMA_JSON).unwrap();
    let sea_orm_codegen = prisma_to_sea_orm_codegen_with_options(
        prisma_dmmf_datamodel,
        "example_db_with_options",
        "public",
        &CodegenOptions {
            enum_value_traits: true,
            enum_serde: true,
        },
    )
    .unwrap();
    fs::write(
        Path::new(&out_dir).join("example_db_with_options_codegen.rs"),
        sea_orm_codegen,
    )
    .unwrap();
}
