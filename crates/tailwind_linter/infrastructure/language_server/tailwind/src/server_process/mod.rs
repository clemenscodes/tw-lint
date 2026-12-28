use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::process::Child;

#[derive(Debug)]
pub(crate) struct ServerProcess {
    child: Child,
}

impl Layer for ServerProcess {
    type Layer = InfrastructureLayer;
}

impl From<Child> for ServerProcess {
    fn from(child: Child) -> Self {
        Self { child }
    }
}

impl Drop for ServerProcess {
    fn drop(&mut self) {
        drop(self.child.kill());
        drop(self.child.wait());
    }
}
