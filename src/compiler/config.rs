use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct CompilerConfig {
    pub input: PathBuf,
    pub language: String,
    pub target: TargetTriple,
    pub output: Option<PathBuf>,
    pub optimization: OptimizationLevel,
    pub emit_ir: bool,
    pub run: bool,
}

#[derive(Debug, Copy, Clone)]
pub enum OptimizationLevel {
    O0,
    O1,
    O2,
    O3,
}

#[derive(Debug, Copy, Clone)]
pub enum TargetTriple {
    Native,
    Wasm,
    Llvm,
    Jvm,
    Dotnet,
}

impl TargetTriple {
    pub fn from_str(target: &str) -> Option<Self> {
        match target.to_ascii_lowercase().as_str() {
            "native" => Some(Self::Native),
            "wasm" => Some(Self::Wasm),
            "llvm" => Some(Self::Llvm),
            "jvm" => Some(Self::Jvm),
            "dotnet" => Some(Self::Dotnet),
            _ => None,
        }
    }
}
