use std::stringify;

pub trait Parsable
where
    Self: Sized,
{
    fn from_str(value: &str) -> Option<Self>;
}

macro_rules! declare_enum {
    (enum $name: ident { $($field: ident),+ }) => {
        #[repr(i32)]
        pub enum $name {
            $($field),+
        }
        impl Parsable for $name {
            fn from_str(value: &str) -> Option<$name> {

                match value.to_lowercase().split('-').collect::<Vec<_>>().join("").as_str() {
                    $(stringify!($field) => Some($name::$field),)+
                    _ => None,
                }
            }
        }
    };
}

declare_enum! {
    enum PositionType {
        FullTime,
        Apprenticeship
    }
}
