use domain_driven_design_core::layer::{Layer, PresentationLayer};
use std::io::{BufRead, Write};
use tailwind_linter_application::linter::ports::LinterPorts;
use tailwind_linter_application::setting::Setting;
use tailwind_linter_infrastructure_dialogue_terminal::Dialogue;
use tailwind_linter_infrastructure_language_server_tailwind::LanguageServer;
use tailwind_linter_infrastructure_language_server_tailwind::configuration::ServerConfiguration;
use tailwind_linter_infrastructure_source_tree_file_system::SourceTree;

#[derive(Clone, Debug)]
pub(crate) struct Adapters<InputType, OutputType> {
    dialogue: Dialogue<InputType, OutputType>,
    language_server: LanguageServer,
    source_tree: SourceTree,
}

impl<InputType, OutputType> Layer for Adapters<InputType, OutputType> {
    type Layer = PresentationLayer;
}

impl<InputType, OutputType> From<(&Setting, Dialogue<InputType, OutputType>)>
    for Adapters<InputType, OutputType>
{
    fn from((setting, dialogue): (&Setting, Dialogue<InputType, OutputType>)) -> Self {
        Self {
            dialogue,
            language_server: LanguageServer::from(ServerConfiguration::from(setting)),
            source_tree: SourceTree::from(setting),
        }
    }
}

impl<InputType: BufRead, OutputType: Write> LinterPorts for Adapters<InputType, OutputType> {
    type Dialogue = Dialogue<InputType, OutputType>;
    type LanguageServer = LanguageServer;
    type SourceTree = SourceTree;

    fn dialogue(&self) -> &Self::Dialogue {
        &self.dialogue
    }

    fn language_server(&self) -> &Self::LanguageServer {
        &self.language_server
    }

    fn source_tree(&self) -> &Self::SourceTree {
        &self.source_tree
    }
}
