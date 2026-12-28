use alloc::string::String;
use core::ops::Range;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Replacement {
    start_character: usize,
    end_character: usize,
    text: String,
}

impl Layer for Replacement {
    type Layer = DomainLayer;
}

impl ValueObject for Replacement {}

impl Replacement {
    pub fn start_character(&self) -> usize {
        self.start_character
    }

    pub fn end_character(&self) -> usize {
        self.end_character
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<(Range<usize>, String)> for Replacement {
    fn from((characters, text): (Range<usize>, String)) -> Self {
        Self {
            start_character: characters.start,
            end_character: characters.end,
            text,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_replacement_yields_its_characters_and_its_text() {
        let characters = 4..12;

        let replacement = Replacement::from((characters, String::from("w-full")));

        assert_eq!(replacement.start_character(), 4);
        assert_eq!(replacement.end_character(), 12);
        assert_eq!(replacement.text(), "w-full");
    }
}
