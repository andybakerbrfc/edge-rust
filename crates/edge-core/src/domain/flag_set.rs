/// Defines a set of flags.  The values are those of the C++ version.
macro_rules! flag_set {
    (
        $(#[$attribute:meta])*
        $name:ident {
            $($(#[$flag_attribute:meta])* $flag:ident = $value:expr;)*
        }
    ) => {
        $(#[$attribute])*
        #[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
        pub struct $name(u32);

        impl $name {
            pub const NONE: $name = $name(0);
            $($(#[$flag_attribute])* pub const $flag: $name = $name($value);)*

            pub const fn bits(self) -> u32 {
                self.0
            }

            /// The flags of both.
            pub const fn and(self, others: $name) -> $name {
                $name(self.0 | others.0)
            }

            /// All of these flags are set.
            pub const fn contains(self, flags: $name) -> bool {
                self.0 & flags.0 == flags.0
            }

            /// At least one of these flags is set.
            pub const fn intersects(self, flags: $name) -> bool {
                self.0 & flags.0 != 0
            }

            pub fn set(&mut self, flags: $name, on: bool) {
                if on {
                    self.0 |= flags.0;
                } else {
                    self.0 &= !flags.0;
                }
            }
        }
    };
}

pub(crate) use flag_set;
