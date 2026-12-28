pub mod choice;
pub mod entry;
pub mod question;

use crate::dialogue::choice::Choice;
use crate::dialogue::entry::Entry;
use crate::dialogue::question::Question;
use domain_driven_design_application::port::DrivenPort;
use std::error::Error;

pub trait Dialogue: DrivenPort {
    type DialogueError: Error;

    fn try_record_entry(&self, entry: &Entry) -> Result<(), Self::DialogueError>;

    fn try_record_error(&self, error: &dyn Error) -> Result<(), Self::DialogueError>;

    fn try_choose_class(&self, question: &Question) -> Result<Choice, Self::DialogueError>;
}
