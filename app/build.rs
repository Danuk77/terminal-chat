fn main() {
    prost_build::Config::new()
        .compile_protos(
            &["../api/src/schemas/schema.proto"],
            &["../api/src/schemas/"]
        )
        .unwrap();
}
