use crate::diagnostics::reporter::Reporter;
use crate::frontend::Ast;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct IrModule {
    pub language: String,
    pub statements: usize,
}

pub fn lower(ast: &Ast) -> IrModule {
    IrModule {
        language: ast.language.clone(),
        statements: ast.source_len.max(1) / 10,
    }
}

pub fn emit(ir: &IrModule, output: Option<&PathBuf>, reporter: &Reporter) {
    let target = output
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "stdout".to_string());
    reporter.info(format!(
        "emitting IR for {} to {} ({} statements)",
        ir.language, target, ir.statements
    ));
}
