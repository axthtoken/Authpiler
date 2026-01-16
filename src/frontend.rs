use crate::diagnostics::reporter::Reporter;

#[derive(Debug, Clone)]
pub struct Ast {
    pub language: String,
    pub source_len: usize,
}

pub fn parse(language: &str, source: &str, reporter: &Reporter) -> Result<Ast, ()> {
    if source.trim().is_empty() {
        reporter.error("input is empty");
        return Err(());
    }

    reporter.info(format!(
        "parsed {} source ({} bytes)",
        language,
        source.len()
    ));

    Ok(Ast {
        language: language.to_string(),
        source_len: source.len(),
    })
}
