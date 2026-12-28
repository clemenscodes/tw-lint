use crate::dialogue::choice::Choice;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::collections::BTreeSet;
use tailwind_linter_core_class::Class;
use tailwind_linter_core_finding::conflict::Conflict;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct Resolution {
    surplus_classes: BTreeSet<Class>,
    dialogue_end: bool,
}

impl Layer for Resolution {
    type Layer = ApplicationLayer;
}

impl Resolution {
    pub(crate) fn surplus_classes(&self) -> &BTreeSet<Class> {
        &self.surplus_classes
    }

    pub(crate) fn dialogue_end(&self) -> bool {
        self.dialogue_end
    }

    pub(crate) fn settles_conflict(&self, conflict: &Conflict) -> bool {
        self.surplus_classes.contains(conflict.left_class())
            || self.surplus_classes.contains(conflict.right_class())
    }

    pub(crate) fn resolve_conflict(self, conflict: &Conflict, choice: Choice) -> Self {
        let Self {
            mut surplus_classes,
            ..
        } = self;
        match choice {
            Choice::LeftClass => surplus_classes.extend([conflict.right_class().clone()]),
            Choice::RightClass => surplus_classes.extend([conflict.left_class().clone()]),
            Choice::Omission | Choice::DialogueEnd => {}
        }
        let dialogue_end = choice == Choice::DialogueEnd;
        Self {
            surplus_classes,
            dialogue_end,
        }
    }
}
