fn main() {
    prost_build::Config::new()
        .compile_protos(
            &[
                "../api/proto_schemas/message.proto",
                "../api/proto_schemas/server_requests.proto",
                "../api/proto_schemas/auth.proto",
                "../api/proto_schemas/user_details.proto",
                "../api/proto_schemas/general.proto",
                "../api/proto_schemas/events.proto",
            ],
            &["../api/proto_schemas"],
        )
        .unwrap();
}
