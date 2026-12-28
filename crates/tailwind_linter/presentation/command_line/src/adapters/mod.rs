use domain_driven_design_application::layer::{Layer, PresentationLayer};
use std::io::{BufRead, Write};
use std::path::PathBuf;
use tailwind_linter_application::linter::ports::LinterPorts;
use tailwind_linter_application::setting::Setting;
use tailwind_linter_infrastructure_dialogue_terminal::Dialogue;
use tailwind_linter_infrastructure_expression_compiler_regex::ExpressionCompiler;
use tailwind_linter_infrastructure_finding_cache_file_system::FindingCache;
use tailwind_linter_infrastructure_finding_cache_file_system::configuration::CacheConfiguration;
use tailwind_linter_infrastructure_language_server_tailwind::LanguageServer;
use tailwind_linter_infrastructure_language_server_tailwind::configuration::ServerConfiguration;
use tailwind_linter_infrastructure_source_tree_file_system::SourceTree;

#[derive(Clone, Debug)]
pub(crate) struct Adapters<InputType, OutputType> {
    dialogue: Dialogue<InputType, OutputType>,
    expression_compiler: ExpressionCompiler,
    finding_cache: FindingCache,
    language_server: LanguageServer,
    source_tree: SourceTree,
}

impl<InputType, OutputType> Layer for Adapters<InputType, OutputType> {
    type Layer = PresentationLayer;
}

impl<InputType, OutputType> From<(&Setting, Option<PathBuf>, Dialogue<InputType, OutputType>)>
    for Adapters<InputType, OutputType>
{
    fn from(
        (setting, maybe_cache_directory, dialogue): (
            &Setting,
            Option<PathBuf>,
            Dialogue<InputType, OutputType>,
        ),
    ) -> Self {
        let cache_configuration = CacheConfiguration::from((setting, maybe_cache_directory));
        Self {
            dialogue,
            expression_compiler: ExpressionCompiler,
            finding_cache: FindingCache::from(cache_configuration),
            language_server: LanguageServer::from(ServerConfiguration::from(setting)),
            source_tree: SourceTree::from(setting),
        }
    }
}

impl<InputType: BufRead, OutputType: Write> LinterPorts for Adapters<InputType, OutputType> {
    type Dialogue = Dialogue<InputType, OutputType>;
    type ExpressionCompiler = ExpressionCompiler;
    type FindingCache = FindingCache;
    type LanguageServer = LanguageServer;
    type SourceTree = SourceTree;

    fn dialogue(&self) -> &Self::Dialogue {
        &self.dialogue
    }

    fn expression_compiler(&self) -> &Self::ExpressionCompiler {
        &self.expression_compiler
    }

    fn finding_cache(&self) -> &Self::FindingCache {
        &self.finding_cache
    }

    fn language_server(&self) -> &Self::LanguageServer {
        &self.language_server
    }

    fn source_tree(&self) -> &Self::SourceTree {
        &self.source_tree
    }
}
