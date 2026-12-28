#![no_std]

extern crate alloc;

pub mod conflict;
pub mod suggestion;

use crate::conflict::Conflict;
use crate::suggestion::Suggestion;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Finding {
    Suggestion { suggestion: Suggestion },
    Conflict { conflict: Conflict },
}

impl Layer for Finding {
    type Layer = DomainLayer;
}

impl ValueObject for Finding {}
