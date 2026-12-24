use protobuf_codegen::CodeGen;

fn main() {
    CodeGen::new()
        .input("proton.drive.sdk.proto")
        .include("proto")
        .dependency(
            protobuf_well_known_types::get_dependency(
                "protobuf_well_known_types",
            ),
        )
        .generate_and_compile()
        .expect("Failed to generate Proton Drive protobuf bindings");
}