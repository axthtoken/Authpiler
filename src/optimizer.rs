use crate::compiler::config::OptimizationLevel;
use crate::ir::IrModule;

pub fn optimize(mut ir: IrModule, level: OptimizationLevel) -> IrModule {
    let scale = match level {
        OptimizationLevel::O0 => 0,
        OptimizationLevel::O1 => 1,
        OptimizationLevel::O2 => 2,
        OptimizationLevel::O3 => 3,
    };
    ir.statements = ir.statements.saturating_sub(scale);
    ir
}
