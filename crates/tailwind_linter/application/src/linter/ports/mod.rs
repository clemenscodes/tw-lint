use crate::dialogue::Dialogue;
use crate::language_server::LanguageServer;
use crate::source_tree::SourceTree;

pub trait LinterPorts {
    type Dialogue: Dialogue;
    type LanguageServer: LanguageServer;
    type SourceTree: SourceTree;

    fn dialogue(&self) -> &Self::Dialogue;

    fn language_server(&self) -> &Self::LanguageServer;

    fn source_tree(&self) -> &Self::SourceTree;
}
