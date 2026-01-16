use crate::backend::Artifact;
use crate::diagnostics::reporter::Reporter;

pub fn execute(artifact: &Artifact, reporter: &Reporter) -> Result<(), ()> {
    reporter.warn(format!(
        "execution is a stub (target: {:?}, {} bytes)",
        artifact.target,
        artifact.bytes.len()
    ));
    Ok(())
}
