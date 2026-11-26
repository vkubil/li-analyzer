use convert_case::{Case, Casing};
use std::{fmt::Debug, stringify};

pub trait Parsable
where
    Self: Sized,
{
    fn from_str(value: &str) -> Option<Self>;
    fn from_i32(value: i32) -> Option<Self>;
}

macro_rules! declare_enum {
    (enum $name: ident { $($field: ident = $value: expr),+ }) => {

        #[derive(Debug, PartialEq, Clone)]
        #[repr(i32)]
        pub enum $name {
            $($field = $value),+
        }
        impl Parsable for $name {
            fn from_str(value: &str) -> Option<Self> {
                match value.to_case(Case::Pascal).as_str() {
                    $(stringify!($field) => Some($name::$field),)+
                    _ => None,
                }
            }
            fn from_i32(value: i32) -> Option<Self> {
                match value {
                    $($value => Some($name::$field),)+
                    _ => None
                }
            }
        }
        impl ToString for $name {
            fn to_string(&self) -> String {
                match self {
                    $($name::$field => stringify!($field).to_case(Case::Train),)+
                }
            }
        }
    };
}

declare_enum! {
    enum EmploymentType {
        FullTime = 0,
        PartTime = 1,
        SelfEmployed = 2,
        Freelance = 3,
        Contract = 4,
        Internship = 5,
        Apprenticeship = 6,
        Seasonal = 7
    }
}
declare_enum! {
    enum LocationType {
        OnSite = 0,
        Hybrid = 1,
        Remote = 2
    }
}

#[cfg(test)]
mod tests {
    use crate::database::enums::{EmploymentType, LocationType, Parsable};

    #[test]
    fn testas_employment_type_is_string() {
        assert_eq!(
            EmploymentType::from_str("Full-time"),
            Some(EmploymentType::FullTime)
        );
        assert_eq!(EmploymentType::from_str("aaa"), None);
        assert_eq!(
            EmploymentType::from_str("self-employed"),
            Some(EmploymentType::SelfEmployed)
        );
    }
    #[test]
    fn testas_employment_type_is_sveiko_skaiciaus() {
        assert_eq!(
            EmploymentType::from_i32(2),
            Some(EmploymentType::SelfEmployed)
        );
        assert_eq!(EmploymentType::from_i32(8), None);
    }
    #[test]
    fn testas_konvertuoti_enum_i_string() {
        assert_eq!(EmploymentType::FullTime.to_string(), "Full-Time");
        assert_eq!(LocationType::Hybrid.to_string(), "Hybrid");
    }
}
