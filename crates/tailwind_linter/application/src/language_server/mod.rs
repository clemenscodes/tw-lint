pub mod document_finding;
pub mod session;

use crate::language_server::session::Session;
use domain_driven_design_application::port::DrivenPort;
use std::error::Error;

pub trait LanguageServer: DrivenPort {
    type LanguageServerError: Error;
    type Session: Session<SessionError = Self::LanguageServerError>;

    fn try_open_session(&self) -> Result<Self::Session, Self::LanguageServerError>;
}
