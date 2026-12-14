macro_rules! mirror {
    ($a:ty, $b:ty, [$($f:ident),* $(,)?]) => {
        impl From<$a> for $b {
            #[allow(clippy::useless_conversion, reason = "one field list serves both directions")]
            fn from(v: $a) -> Self {
                Self { $($f: v.$f.into()),* }
            }
        }

        impl From<$b> for $a {
            #[allow(clippy::useless_conversion, reason = "one field list serves both directions")]
            fn from(v: $b) -> Self {
                Self { $($f: v.$f.into()),* }
            }
        }
    };
}
