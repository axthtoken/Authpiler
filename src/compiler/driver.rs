use crate::backend;
use crate::compiler::config::{CompilerConfig, OptimizationLevel, TargetTriple};
use crate::diagnostics::reporter::Reporter;
use crate::frontend;
use crate::ir;
use crate::optimizer;
use crate::runtime;
use crate::utils;

pub struct CompileResult {
    pub executed: bool,
}

pub struct CompilerDriver {
    config: CompilerConfig,
    reporter: Reporter,
}

impl CompilerDriver {
    pub fn new(config: CompilerConfig, reporter: Reporter) -> Self {
        Self { config, reporter }
    }

    pub fn compile(&mut self, source: String) -> Result<CompileResult, ()> {
        let language = utils::normalize_language(&self.config.language);
        if !utils::is_supported_language(&language) {
            self.reporter.error(format!(
                "unsupported language: {} (try: {})",
                language,
                utils::supported_language_list()
            ));
            return Err(());
        }

        let ast = frontend::parse(&language, &source, &self.reporter)?;
        let mut ir_module = ir::lower(&ast);

        ir_module = optimizer::optimize(ir_module, self.config.optimization);

        if self.config.emit_ir {
            ir::emit(&ir_module, self.config.output.as_ref(), &self.reporter);
            return Ok(CompileResult { executed: false });
        }

        let artifact = backend::codegen(ir_module, self.config.target, &self.reporter)?;
        let executed = if self.config.run {
            runtime::execute(&artifact, &self.reporter)?;
            true
        } else {
            backend::write_output(&artifact, self.config.output.as_ref(), &self.reporter)?;
            false
        };

        self.reporter.info(format!(
            "build complete (target: {:?}, opt: {:?})",
            self.config.target, self.config.optimization
        ));

        Ok(CompileResult { executed })
    }
}

impl From<OptimizationLevel> for usize {
    fn from(level: OptimizationLevel) -> Self {
        match level {
            OptimizationLevel::O0 => 0,
            OptimizationLevel::O1 => 1,
            OptimizationLevel::O2 => 2,
            OptimizationLevel::O3 => 3,
        }
    }
}

impl TargetTriple {
    pub fn label(self) -> &'static str {
        match self {
            TargetTriple::Native => "native",
            TargetTriple::Wasm => "wasm",
            TargetTriple::Llvm => "llvm",
            TargetTriple::Jvm => "jvm",
            TargetTriple::Dotnet => "dotnet",
        }
    }
}
