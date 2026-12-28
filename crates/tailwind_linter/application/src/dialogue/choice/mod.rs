use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Choice {
    LeftClass,
    RightClass,
    Omission,
    DialogueEnd,
}

impl Layer for Choice {
    type Layer = ApplicationLayer;
}
