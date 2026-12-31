use std::os::unix::ffi::OsStringExt;

fn main() {
    edge::engine::run(std::env::args_os().map(OsStringExt::into_vec).collect());
}
