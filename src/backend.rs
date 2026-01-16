use crate::compiler::config::TargetTriple;
use crate::diagnostics::reporter::Reporter;
use crate::ir::IrModule;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Artifact {
    pub target: TargetTriple,
    pub bytes: Vec<u8>,
    pub summary: String,
}

pub fn codegen(ir: IrModule, target: TargetTriple, reporter: &Reporter) -> Result<Artifact, ()> {
    reporter.info(format!(
        "lowering IR ({} statements) for target {}",
        ir.statements,
        target.label()
    ));

    Ok(Artifact {
        target,
        bytes: vec![0u8; ir.statements.max(1)],
        summary: format!("{} artifact ({} bytes)", target.label(), ir.statements),
    })
}

pub fn write_output(
    artifact: &Artifact,
    output: Option<&PathBuf>,
    reporter: &Reporter,
) -> Result<(), ()> {
    let path = output.cloned().unwrap_or_else(|| PathBuf::from("a.out"));
    if let Err(err) = fs::write(&path, &artifact.bytes) {
        reporter.error(format!("failed to write output: {}", err));
        return Err(());
    }
    reporter.info(format!(
        "wrote {} to {}",
        artifact.summary,
        path.display()
    ));
    Ok(())
}
