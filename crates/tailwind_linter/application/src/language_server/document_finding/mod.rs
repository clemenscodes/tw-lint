pub mod position;
pub mod severity;

use crate::language_server::document_finding::position::Position;
use crate::language_server::document_finding::severity::Severity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DocumentFinding {
    position: Position,
    severity: Severity,
    statement: String,
}

impl Layer for DocumentFinding {
    type Layer = ApplicationLayer;
}

impl DocumentFinding {
    pub fn position(&self) -> Position {
        self.position
    }

    pub fn severity(&self) -> Severity {
        self.severity
    }

    pub fn statement(&self) -> &str {
        &self.statement
    }
}

impl From<(Position, Severity, String)> for DocumentFinding {
    fn from((position, severity, statement): (Position, Severity, String)) -> Self {
        Self {
            position,
            severity,
            statement,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_finding_yields_its_position_its_severity_and_its_statement() {
        let position = Position::from((3, 14));
        let statement = String::from("a statement");

        let document_finding = DocumentFinding::from((position, Severity::Remark, statement));

        assert_eq!(document_finding.position(), position);
        assert_eq!(document_finding.severity(), Severity::Remark);
        assert_eq!(document_finding.statement(), "a statement");
    }
}
