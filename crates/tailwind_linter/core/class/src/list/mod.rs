pub mod replacement;

use crate::Class;
use crate::list::replacement::Replacement;
use alloc::collections::BTreeSet;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::cmp::Reverse;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ClassList {
    classes: Vec<Class>,
}

impl Layer for ClassList {
    type Layer = DomainLayer;
}

impl ValueObject for ClassList {}

impl ClassList {
    pub fn classes(&self) -> &[Class] {
        &self.classes
    }

    pub fn remove_duplicates(&self) -> Self {
        let mut distinct_classes = BTreeSet::new();
        self.classes
            .iter()
            .filter(|class| distinct_classes.insert(*class))
            .cloned()
            .collect()
    }

    pub fn remove_classes(&self, surplus_classes: &BTreeSet<Class>) -> Self {
        self.classes
            .iter()
            .filter(|class| !surplus_classes.contains(class))
            .cloned()
            .collect()
    }

    pub fn replace_classes(&self, replacements: &[Replacement]) -> Self {
        let mut characters: Vec<char> = self.to_string().chars().collect();
        let mut descending_replacements: Vec<&Replacement> = replacements.iter().collect();
        descending_replacements.sort_by_key(|replacement| Reverse(replacement.start_character()));
        for replacement in descending_replacements {
            let character_count = characters.len();
            let start_character = replacement.start_character().min(character_count);
            let end_character = replacement
                .end_character()
                .clamp(start_character, character_count);
            let replacement_characters = replacement.text().chars();
            drop(characters.splice(start_character..end_character, replacement_characters));
        }
        let text = String::from_iter(characters);
        Self::from(text.as_str())
    }
}

impl From<&str> for ClassList {
    fn from(text: &str) -> Self {
        text.split_whitespace()
            .map(|class_text| Class::from(String::from(class_text)))
            .collect()
    }
}

impl FromIterator<Class> for ClassList {
    fn from_iter<Classes: IntoIterator<Item = Class>>(classes: Classes) -> Self {
        let classes = Vec::from_iter(classes);
        Self { classes }
    }
}

impl fmt::Display for ClassList {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let class_texts: Vec<String> = self.classes.iter().map(Class::to_string).collect();
        formatter.write_str(&class_texts.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod helper {
        use super::*;

        pub(super) fn class_factory(text: &str) -> Class {
            Class::from(String::from(text))
        }
    }

    #[test]
    fn a_class_list_reads_as_its_classes_with_a_space_between() {
        let classes = [
            helper::class_factory("flex"),
            helper::class_factory("gap-2"),
        ];

        let class_list = ClassList::from_iter(classes.clone());

        assert_eq!(class_list.to_string(), "flex gap-2");
        assert_eq!(class_list.classes(), classes);
    }

    #[test]
    fn a_text_is_the_list_of_its_words() {
        let text = " flex  gap-2\n";

        let class_list = ClassList::from(text);

        assert_eq!(class_list.to_string(), "flex gap-2");
    }

    #[test]
    fn the_first_of_two_equal_classes_remains() {
        let class_list = ClassList::from("flex gap-2 flex");

        let distinct_class_list = class_list.remove_duplicates();

        assert_eq!(distinct_class_list, ClassList::from("flex gap-2"));
    }

    #[test]
    fn surplus_classes_leave_the_list() {
        let class_list = ClassList::from("block flex gap-2");
        let surplus_classes = BTreeSet::from([helper::class_factory("block")]);

        let next_class_list = class_list.remove_classes(&surplus_classes);

        assert_eq!(next_class_list, ClassList::from("flex gap-2"));
    }

    #[test]
    fn replacements_never_move_each_other() {
        let class_list = ClassList::from("w-[100%] flex h-[100%]");
        let replacements = [
            Replacement::from((0..8, String::from("w-full"))),
            Replacement::from((14..22, String::from("h-full"))),
        ];

        let next_class_list = class_list.replace_classes(&replacements);

        assert_eq!(next_class_list, ClassList::from("w-full flex h-full"));
    }

    #[test]
    fn a_replacement_past_the_end_of_the_list_joins_its_end() {
        let class_list = ClassList::from("flex");
        let replacements = [Replacement::from((9..12, String::from(" gap-2")))];

        let next_class_list = class_list.replace_classes(&replacements);

        assert_eq!(next_class_list, ClassList::from("flex gap-2"));
    }
}
