fn main() {
    println!("cargo:rerun-if-changed=../../../proto/windkiln/v1/garden.proto");
    connectrpc_build::Config::new()
        .files(&["../../../proto/windkiln/v1/garden.proto"])
        .includes(&["../../../proto"])
        .include_file("_connectrpc.rs")
        .compile()
        .expect("compile the Windkiln Connect schema with protoc");
}
