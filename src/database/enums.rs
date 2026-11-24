use std::stringify;

pub trait Parsable
where
    Self: Sized,
{
    fn from_str(value: &str) -> Option<Self>;
}

fn to_titlecase(value: &str) -> String {
    format!(
        "{}{}",
        value[0..1].to_uppercase(),
        value[1..].to_lowercase()
    )
}

macro_rules! declare_enum {
    (enum $name: ident { $($field: ident),+ }) => {
        #[derive(Debug, PartialEq, Clone)]
        #[repr(i32)]
        pub enum $name {
            $($field),+
        }
        impl Parsable for $name {
            fn from_str(value: &str) -> Option<$name> {
                match value.to_lowercase().split('-').map(|fragment| to_titlecase(fragment)).collect::<Vec<_>>().join("").as_str() {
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
        PartTime,
        SelfEmployed,
        Freelance,
        Contract,
        Internship,
        Apprenticeship,
        Seasonal
    }
}
declare_enum! {
    enum LocationType {
        OnSite,
        Hybrid,
        Remote
    }
}

#[cfg(test)]
mod tests {
    use crate::database::enums::{Parsable, PositionType};

    #[test]
    fn test_position_type() {
        assert_eq!(
            PositionType::from_str("Full-time"),
            Some(PositionType::FullTime)
        );
        assert_eq!(PositionType::from_str("aaa"), None);
        assert_eq!(
            PositionType::from_str("self-employed"),
            Some(PositionType::SelfEmployed)
        );
    }
}
