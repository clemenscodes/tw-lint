mod batch_block;
mod location;
mod resolution;

use crate::dialogue::Dialogue;
use crate::dialogue::choice::Choice;
use crate::dialogue::entry::Entry;
use crate::dialogue::question::Question;
use crate::language_server::LanguageServer;
use crate::language_server::session::Session;
use crate::lint::mode::LintMode;
use crate::linter::block_linter::batch_block::BatchBlock;
use crate::linter::block_linter::location::BlockLocation;
use crate::linter::block_linter::resolution::Resolution;
use crate::linter::error::{LinterError, LinterPortsError};
use crate::linter::ports::LinterPorts;
use crate::linter::verdict::Verdict;
use crate::source_tree::SourceTree;
use crate::source_tree::document::SourceDocument;
use crate::source_tree::path::SourcePath;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use std::collections::{BTreeMap, BTreeSet};
use tailwind_linter_core_block::Block;
use tailwind_linter_core_block::rewrite::BlockRewrite;
use tailwind_linter_core_block::scanner::BlockScanner;
use tailwind_linter_core_class::list::ClassList;
use tailwind_linter_core_class::list::replacement::Replacement;
use tailwind_linter_core_finding::Finding;
use tailwind_linter_core_finding::conflict::Conflict;

type LocationConflicts = BTreeMap<BlockLocation, Vec<Conflict>>;

type LocationReplacements = BTreeMap<BlockLocation, Vec<Replacement>>;

#[derive(Clone, Debug)]
pub(crate) struct BlockLinter<'lint, LinterPortsType> {
    linter_ports: &'lint LinterPortsType,
    block_scanner: &'lint BlockScanner,
}

impl<LinterPortsType> Layer for BlockLinter<'_, LinterPortsType> {
    type Layer = ApplicationLayer;
}

impl<'lint, LinterPortsType> From<(&'lint LinterPortsType, &'lint BlockScanner)>
    for BlockLinter<'lint, LinterPortsType>
{
    fn from((linter_ports, block_scanner): (&'lint LinterPortsType, &'lint BlockScanner)) -> Self {
        Self {
            linter_ports,
            block_scanner,
        }
    }
}

impl<LinterPortsType> BlockLinter<'_, LinterPortsType> {
    pub(crate) const BATCH_SIZE: usize = 2000;
}

impl<LinterPortsType: LinterPorts> BlockLinter<'_, LinterPortsType> {
    pub(crate) fn try_lint_blocks(
        &self,
        mode: LintMode,
    ) -> Result<Verdict, LinterPortsError<LinterPortsType>> {
        match mode {
            LintMode::Check => self.try_check_blocks(),
            LintMode::Fix => self.try_fix_blocks(),
            LintMode::Resolution => self.try_resolve_conflicts(),
        }
    }

    fn try_check_blocks(&self) -> Result<Verdict, LinterPortsError<LinterPortsType>> {
        let mut maybe_source_path = None;
        let mut conflicts = BTreeSet::new();
        let mut suggestion_count = 0;
        self.try_inspect_blocks(|batch_block, finding| {
            let source_path = batch_block.source_path();
            let line = batch_block.block().line();
            let entry = match finding {
                Finding::Suggestion { suggestion } => {
                    suggestion_count += 1;
                    let statement = String::from(suggestion.statement());
                    Entry::Suggestion { line, statement }
                }
                Finding::Conflict { conflict } => {
                    if !conflicts.insert((source_path.clone(), line, conflict.sort_classes())) {
                        return Ok(());
                    }
                    Entry::Conflict {
                        line,
                        left_class: conflict.left_class().to_string(),
                        right_class: conflict.right_class().to_string(),
                    }
                }
            };
            self.try_record_heading(&mut maybe_source_path, source_path)?;
            self.try_record_entry(&entry)
        })?;
        let conflict_count = conflicts.len();
        let entry = Entry::CheckSummary {
            suggestion_count,
            conflict_count,
        };
        self.try_record_entry(&entry)
            .map(|()| Verdict::from(suggestion_count + conflict_count))
    }

    fn try_fix_blocks(&self) -> Result<Verdict, LinterPortsError<LinterPortsType>> {
        let mut maybe_source_path = None;
        let mut location_replacements = LocationReplacements::new();
        let mut fix_count = 0;
        let mut conflict_count = 0;
        self.try_inspect_blocks(|batch_block, finding| match finding {
            Finding::Suggestion { suggestion } => {
                location_replacements
                    .entry(batch_block.location())
                    .or_default()
                    .push(suggestion.replacement().clone());
                fix_count += 1;
                let entry = Entry::Fix {
                    line: batch_block.block().line(),
                    statement: String::from(suggestion.statement()),
                };
                self.try_record_heading(&mut maybe_source_path, batch_block.source_path())?;
                self.try_record_entry(&entry)
            }
            Finding::Conflict { .. } => {
                conflict_count += 1;
                Ok(())
            }
        })?;
        let layout_count = self.try_rewrite_fixed_blocks(&location_replacements)?;
        let entry = Entry::FixSummary {
            fix_count,
            layout_count,
            conflict_count,
        };
        self.try_record_entry(&entry).map(|()| Verdict::Acceptance)
    }

    fn try_rewrite_fixed_blocks(
        &self,
        location_replacements: &LocationReplacements,
    ) -> Result<usize, LinterPortsError<LinterPortsType>> {
        let mut layout_count = 0;
        for source_path in self.try_list_paths()? {
            let source_document = self.try_read_document(&source_path)?;
            let mut block_rewrites = Vec::new();
            for block in self
                .block_scanner
                .scan_blocks(source_document.source_text())
            {
                let location = BlockLocation::from((&source_path, &block));
                let replacements = location_replacements
                    .get(&location)
                    .map_or(&[][..], Vec::as_slice);
                let class_list = block
                    .class_list()
                    .replace_classes(replacements)
                    .remove_duplicates();
                let block_rewrite = block.compose_rewrite(&class_list);
                if block_rewrite.text() != block.text() {
                    layout_count += usize::from(replacements.is_empty());
                    block_rewrites.push(block_rewrite);
                }
            }
            self.try_rewrite_document(&source_document, &block_rewrites)?;
        }
        Ok(layout_count)
    }

    fn try_resolve_conflicts(&self) -> Result<Verdict, LinterPortsError<LinterPortsType>> {
        let mut location_conflicts = LocationConflicts::new();
        self.try_inspect_blocks(|batch_block, finding| {
            match finding {
                Finding::Suggestion { .. } => {}
                Finding::Conflict { conflict } => {
                    let sorted_conflict = conflict.sort_classes();
                    let conflicts = location_conflicts
                        .entry(batch_block.location())
                        .or_default();
                    if !conflicts.contains(&sorted_conflict) {
                        conflicts.push(sorted_conflict);
                    }
                }
            }
            Ok(())
        })?;
        let mut class_count = 0;
        for source_path in self.try_list_paths()? {
            let source_document = self.try_read_document(&source_path)?;
            let mut block_rewrites = Vec::new();
            for block in self
                .block_scanner
                .scan_blocks(source_document.source_text())
            {
                let location = BlockLocation::from((&source_path, &block));
                let conflicts = location_conflicts.remove(&location).unwrap_or_default();
                let resolution = self.try_choose_classes(&source_path, &block, &conflicts)?;
                if resolution.dialogue_end() {
                    location_conflicts.clear();
                }
                let surplus_classes = resolution.surplus_classes();
                if !surplus_classes.is_empty() {
                    class_count += surplus_classes.len();
                    let class_list = block.class_list().remove_classes(surplus_classes);
                    block_rewrites.push(block.compose_rewrite(&class_list));
                }
            }
            self.try_rewrite_document(&source_document, &block_rewrites)?;
        }
        let entry = Entry::ResolutionSummary { class_count };
        self.try_record_entry(&entry).map(|()| Verdict::Acceptance)
    }

    fn try_choose_classes(
        &self,
        source_path: &SourcePath,
        block: &Block,
        conflicts: &[Conflict],
    ) -> Result<Resolution, LinterPortsError<LinterPortsType>> {
        let dialogue = self.linter_ports.dialogue();
        let mut resolution = Resolution::default();
        for conflict in conflicts {
            if resolution.dialogue_end() || resolution.settles_conflict(conflict) {
                continue;
            }
            let classes = [conflict.left_class(), conflict.right_class()].map(ToString::to_string);
            let question = Question::from((source_path.clone(), block.line(), classes));
            let choice: Choice = dialogue
                .try_choose_class(&question)
                .map_err(LinterError::wrap_dialogue_error)?;
            resolution = resolution.resolve_conflict(conflict, choice);
        }
        Ok(resolution)
    }

    fn try_inspect_blocks(
        &self,
        mut try_record_finding: impl FnMut(
            &BatchBlock,
            &Finding,
        ) -> Result<(), LinterPortsError<LinterPortsType>>,
    ) -> Result<(), LinterPortsError<LinterPortsType>> {
        let mut session = self
            .linter_ports
            .language_server()
            .try_open_session()
            .map_err(LinterError::wrap_language_server_error)?;
        let mut batch = Vec::new();
        let mut block_count = 0;
        let mut source_paths = self.try_list_paths()?.into_iter().peekable();
        while let Some(source_path) = source_paths.next() {
            let source_document = self.try_read_document(&source_path)?;
            let blocks = self
                .block_scanner
                .scan_blocks(source_document.source_text());
            block_count += blocks.len();
            batch.extend(
                blocks
                    .into_iter()
                    .map(|block| BatchBlock::from((source_path.clone(), block))),
            );
            let last_document = source_paths.peek().is_none();
            while batch.len() >= Self::BATCH_SIZE || (last_document && !batch.is_empty()) {
                let batch_size = batch.len().min(Self::BATCH_SIZE);
                let batch_blocks: Vec<BatchBlock> = batch.drain(..batch_size).collect();
                let class_lists: Vec<ClassList> = batch_blocks
                    .iter()
                    .map(|batch_block| batch_block.block().class_list().clone())
                    .collect();
                let class_findings = session
                    .try_inspect_class_lists(&class_lists)
                    .map_err(LinterError::wrap_language_server_error)?;
                for class_finding in class_findings {
                    if let Some(batch_block) = batch_blocks.get(class_finding.list_index()) {
                        try_record_finding(batch_block, class_finding.finding())?;
                    }
                }
            }
        }
        session
            .try_close_session()
            .map_err(LinterError::wrap_language_server_error)?;
        match block_count {
            0 => Err(LinterError::BlockAbsence),
            _ => Ok(()),
        }
    }

    fn try_record_heading(
        &self,
        maybe_source_path: &mut Option<SourcePath>,
        source_path: &SourcePath,
    ) -> Result<(), LinterPortsError<LinterPortsType>> {
        if maybe_source_path.as_ref() == Some(source_path) {
            return Ok(());
        }
        *maybe_source_path = Some(source_path.clone());
        let source_path = source_path.clone();
        self.try_record_entry(&Entry::SourceHeading { source_path })
    }

    fn try_record_entry(&self, entry: &Entry) -> Result<(), LinterPortsError<LinterPortsType>> {
        self.linter_ports
            .dialogue()
            .try_record_entry(entry)
            .map_err(LinterError::wrap_dialogue_error)
    }

    fn try_list_paths(&self) -> Result<Vec<SourcePath>, LinterPortsError<LinterPortsType>> {
        self.linter_ports
            .source_tree()
            .try_list_paths()
            .map_err(LinterError::wrap_source_tree_error)
    }

    fn try_read_document(
        &self,
        source_path: &SourcePath,
    ) -> Result<SourceDocument, LinterPortsError<LinterPortsType>> {
        self.linter_ports
            .source_tree()
            .try_read_document(source_path)
            .map_err(LinterError::wrap_source_tree_error)
    }

    fn try_rewrite_document(
        &self,
        source_document: &SourceDocument,
        block_rewrites: &[BlockRewrite],
    ) -> Result<(), LinterPortsError<LinterPortsType>> {
        if block_rewrites.is_empty() {
            return Ok(());
        }
        let source_path = source_document.source_path().clone();
        let source_text = source_document.source_text().rewrite_blocks(block_rewrites);
        let rewritten_document = SourceDocument::from((source_path, source_text));
        self.linter_ports
            .source_tree()
            .try_write_document(&rewritten_document)
            .map_err(LinterError::wrap_source_tree_error)
    }
}
