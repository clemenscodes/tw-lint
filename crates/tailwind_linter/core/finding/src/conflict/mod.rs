use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use tailwind_linter_core_class::Class;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Conflict {
    left_class: Class,
    right_class: Class,
}

impl Layer for Conflict {
    type Layer = DomainLayer;
}

impl ValueObject for Conflict {}

impl Conflict {
    pub fn left_class(&self) -> &Class {
        &self.left_class
    }

    pub fn right_class(&self) -> &Class {
        &self.right_class
    }

    pub fn sort_classes(&self) -> Self {
        let left_class = self.left_class.clone().min(self.right_class.clone());
        let right_class = self.left_class.clone().max(self.right_class.clone());
        Self {
            left_class,
            right_class,
        }
    }
}

impl From<(Class, Class)> for Conflict {
    fn from((left_class, right_class): (Class, Class)) -> Self {
        Self {
            left_class,
            right_class,
        }
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    pub mod fixture {
        use crate::conflict::Conflict;
        use tailwind_linter_core_class::Class;

        pub fn conflict_factory(left_class: &str, right_class: &str) -> Conflict {
            let left_class = Class::from(String::from(left_class));
            let right_class = Class::from(String::from(right_class));
            Conflict::from((left_class, right_class))
        }
    }

    #[test]
    fn both_directions_of_a_conflict_sort_to_the_same_conflict() {
        let conflict = fixture::conflict_factory("block", "flex");
        let reverse_conflict = fixture::conflict_factory("flex", "block");

        let next_conflict = reverse_conflict.sort_classes();

        assert_eq!(next_conflict, conflict);
        assert_eq!(conflict.sort_classes(), conflict);
        assert_eq!(conflict.left_class().to_string(), "block");
        assert_eq!(conflict.right_class().to_string(), "flex");
    }
}
