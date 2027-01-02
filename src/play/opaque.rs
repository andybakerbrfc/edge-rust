//! Types of C++ which Rust only has pointers to.

#![allow(non_camel_case_types)]

macro_rules! opaque {
    ($($name:ident)*) => {
        $(
            #[repr(C)]
            pub struct $name {
                _private: [u8; 0],
            }
        )*
    };
}

opaque! {
    // the renderer
    abstract_shader_c image_c
    // the network
    net_node_c
}
