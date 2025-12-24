extern crate prost_build;

fn main() {
    prost_build::compile_protos(
        &[
            "proto_schemas/message.proto",
            "proto_schemas/auth.proto",
            "proto_schemas/user_details.proto",
            "proto_schemas/general.proto",
        ],
        &["src/schemas/"],
    )
    .unwrap();
}
