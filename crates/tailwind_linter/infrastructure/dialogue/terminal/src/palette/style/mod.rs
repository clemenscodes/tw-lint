use domain_driven_design_application::layer::{InfrastructureLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Style {
    Emphasis,
    Detail,
    Danger,
    Caution,
}

impl Layer for Style {
    type Layer = InfrastructureLayer;
}
