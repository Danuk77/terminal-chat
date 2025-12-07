extern crate prost_build;

fn main() {
    prost_build::compile_protos(&["src/schemas/schema.proto"],
                                &["src/"]).unwrap();
}
