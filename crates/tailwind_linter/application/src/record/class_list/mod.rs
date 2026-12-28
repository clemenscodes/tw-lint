use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
use tailwind_linter_core_class::Class;
use tailwind_linter_core_class::list::ClassList;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClassListRecord {
    class_texts: Vec<String>,
}

impl Layer for ClassListRecord {
    type Layer = ApplicationLayer;
}

impl ClassListRecord {
    pub fn class_texts(&self) -> &[String] {
        &self.class_texts
    }
}

impl FromIterator<String> for ClassListRecord {
    fn from_iter<ClassTexts: IntoIterator<Item = String>>(class_texts: ClassTexts) -> Self {
        let class_texts = Vec::from_iter(class_texts);
        Self { class_texts }
    }
}

impl From<&ClassList> for ClassListRecord {
    fn from(class_list: &ClassList) -> Self {
        class_list.classes().iter().map(Class::to_string).collect()
    }
}

impl fmt::Display for ClassListRecord {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.class_texts.join(" "))
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;

    pub mod fixture {
        use crate::record::class_list::ClassListRecord;

        pub fn class_list_record_factory(text: &str) -> ClassListRecord {
            text.split_whitespace().map(String::from).collect()
        }
    }

    #[test]
    fn a_record_of_a_class_list_reads_as_the_list() {
        let class_list = ClassList::from("flex gap-2");

        let class_list_record = ClassListRecord::from(&class_list);

        assert_eq!(class_list_record.class_texts(), ["flex", "gap-2"]);
        assert_eq!(class_list_record.to_string(), class_list.to_string());
    }
}
