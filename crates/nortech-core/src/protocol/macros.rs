macro_rules! messages {
    (
        $(#[$enum_meta:meta])*
        $vis:vis enum $enum:ident {
            $(
                $(#[$meta:meta])*
                $variant:ident($msg:ident) $($flag:ident)? { $($fields:tt)* }
            ),* $(,)?
        }
    ) => {
        $(
            $crate::protocol::macros::messages!(
                @struct [$($flag)?] [$(#[$meta])*] $vis $msg { $($fields)* }
            );

            impl From<$msg> for $enum {
                fn from(value: $msg) -> Self {
                    Self::$variant(value)
                }
            }
        )*

        $(#[$enum_meta])*
        #[derive(Clone, ::serde::Serialize, ::serde::Deserialize)]
        $vis enum $enum {
            $($variant($msg),)*
        }

        impl ::std::fmt::Debug for $enum {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                match self {
                    $(Self::$variant(msg) => ::std::fmt::Debug::fmt(msg, f),)*
                }
            }
        }
    };

    (@struct [] [$($attr:tt)*] $vis:vis $msg:ident $body:tt) => {
        $crate::protocol::macros::messages!(
            @body [#[derive(Debug)] $($attr)*] $vis $msg $body
        );
    };
    (@struct [custom_debug] [$($attr:tt)*] $vis:vis $msg:ident $body:tt) => {
        $crate::protocol::macros::messages!(@body [$($attr)*] $vis $msg $body);
    };
    (@struct [$flag:ident] $($rest:tt)*) => {
        compile_error!(concat!(
            "unknown message flag `", stringify!($flag),
            "`, expected `custom_debug`"
        ));
    };

    (@body [$($attr:tt)*] $vis:vis $msg:ident {}) => {
        $($attr)*
        #[derive(Clone, ::serde::Serialize, ::serde::Deserialize)]
        $vis struct $msg;
    };
    (@body [$($attr:tt)*] $vis:vis $msg:ident { $($fields:tt)+ }) => {
        $($attr)*
        #[derive(Clone, ::serde::Serialize, ::serde::Deserialize)]
        $vis struct $msg { $($fields)+ }
    };
}

pub(crate) use messages;
