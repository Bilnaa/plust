#![allow(nonstandard_style)]
// Generated from grammar/Plust.g4 by ANTLR 4.13.2
use antlr4rust::tree::ParseTreeListener;
use super::plustparser::*;

pub trait PlustListener<'input> : ParseTreeListener<'input,PlustParserContextType>{
/**
 * Enter a parse tree produced by {@link PlustParser#importDecl}.
 * @param ctx the parse tree
 */
fn enter_importDecl(&mut self, _ctx: &ImportDeclContext<'input>) { }
/**
 * Exit a parse tree produced by {@link PlustParser#importDecl}.
 * @param ctx the parse tree
 */
fn exit_importDecl(&mut self, _ctx: &ImportDeclContext<'input>) { }
/**
 * Enter a parse tree produced by {@link PlustParser#program}.
 * @param ctx the parse tree
 */
fn enter_program(&mut self, _ctx: &ProgramContext<'input>) { }
/**
 * Exit a parse tree produced by {@link PlustParser#program}.
 * @param ctx the parse tree
 */
fn exit_program(&mut self, _ctx: &ProgramContext<'input>) { }
/**
 * Enter a parse tree produced by {@link PlustParser#module}.
 * @param ctx the parse tree
 */
fn enter_module(&mut self, _ctx: &ModuleContext<'input>) { }
/**
 * Exit a parse tree produced by {@link PlustParser#module}.
 * @param ctx the parse tree
 */
fn exit_module(&mut self, _ctx: &ModuleContext<'input>) { }
/**
 * Enter a parse tree produced by {@link PlustParser#gameDeclaration}.
 * @param ctx the parse tree
 */
fn enter_gameDeclaration(&mut self, _ctx: &GameDeclarationContext<'input>) { }
/**
 * Exit a parse tree produced by {@link PlustParser#gameDeclaration}.
 * @param ctx the parse tree
 */
fn exit_gameDeclaration(&mut self, _ctx: &GameDeclarationContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code SetupPhase}
 * labeled alternative in {@link PlustParser#phase}.
 * @param ctx the parse tree
 */
fn enter_SetupPhase(&mut self, _ctx: &SetupPhaseContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code SetupPhase}
 * labeled alternative in {@link PlustParser#phase}.
 * @param ctx the parse tree
 */
fn exit_SetupPhase(&mut self, _ctx: &SetupPhaseContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code InputPhase}
 * labeled alternative in {@link PlustParser#phase}.
 * @param ctx the parse tree
 */
fn enter_InputPhase(&mut self, _ctx: &InputPhaseContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code InputPhase}
 * labeled alternative in {@link PlustParser#phase}.
 * @param ctx the parse tree
 */
fn exit_InputPhase(&mut self, _ctx: &InputPhaseContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code RulesPhase}
 * labeled alternative in {@link PlustParser#phase}.
 * @param ctx the parse tree
 */
fn enter_RulesPhase(&mut self, _ctx: &RulesPhaseContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code RulesPhase}
 * labeled alternative in {@link PlustParser#phase}.
 * @param ctx the parse tree
 */
fn exit_RulesPhase(&mut self, _ctx: &RulesPhaseContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code PlayPhase}
 * labeled alternative in {@link PlustParser#phase}.
 * @param ctx the parse tree
 */
fn enter_PlayPhase(&mut self, _ctx: &PlayPhaseContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code PlayPhase}
 * labeled alternative in {@link PlustParser#phase}.
 * @param ctx the parse tree
 */
fn exit_PlayPhase(&mut self, _ctx: &PlayPhaseContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code EndPhase}
 * labeled alternative in {@link PlustParser#phase}.
 * @param ctx the parse tree
 */
fn enter_EndPhase(&mut self, _ctx: &EndPhaseContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code EndPhase}
 * labeled alternative in {@link PlustParser#phase}.
 * @param ctx the parse tree
 */
fn exit_EndPhase(&mut self, _ctx: &EndPhaseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link PlustParser#functionDeclaration}.
 * @param ctx the parse tree
 */
fn enter_functionDeclaration(&mut self, _ctx: &FunctionDeclarationContext<'input>) { }
/**
 * Exit a parse tree produced by {@link PlustParser#functionDeclaration}.
 * @param ctx the parse tree
 */
fn exit_functionDeclaration(&mut self, _ctx: &FunctionDeclarationContext<'input>) { }
/**
 * Enter a parse tree produced by {@link PlustParser#parameters}.
 * @param ctx the parse tree
 */
fn enter_parameters(&mut self, _ctx: &ParametersContext<'input>) { }
/**
 * Exit a parse tree produced by {@link PlustParser#parameters}.
 * @param ctx the parse tree
 */
fn exit_parameters(&mut self, _ctx: &ParametersContext<'input>) { }
/**
 * Enter a parse tree produced by {@link PlustParser#block}.
 * @param ctx the parse tree
 */
fn enter_block(&mut self, _ctx: &BlockContext<'input>) { }
/**
 * Exit a parse tree produced by {@link PlustParser#block}.
 * @param ctx the parse tree
 */
fn exit_block(&mut self, _ctx: &BlockContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code VarStatement}
 * labeled alternative in {@link PlustParser#statement}.
 * @param ctx the parse tree
 */
fn enter_VarStatement(&mut self, _ctx: &VarStatementContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code VarStatement}
 * labeled alternative in {@link PlustParser#statement}.
 * @param ctx the parse tree
 */
fn exit_VarStatement(&mut self, _ctx: &VarStatementContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code IfStatement}
 * labeled alternative in {@link PlustParser#statement}.
 * @param ctx the parse tree
 */
fn enter_IfStatement(&mut self, _ctx: &IfStatementContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code IfStatement}
 * labeled alternative in {@link PlustParser#statement}.
 * @param ctx the parse tree
 */
fn exit_IfStatement(&mut self, _ctx: &IfStatementContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code WhileStatement}
 * labeled alternative in {@link PlustParser#statement}.
 * @param ctx the parse tree
 */
fn enter_WhileStatement(&mut self, _ctx: &WhileStatementContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code WhileStatement}
 * labeled alternative in {@link PlustParser#statement}.
 * @param ctx the parse tree
 */
fn exit_WhileStatement(&mut self, _ctx: &WhileStatementContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code ForStatement}
 * labeled alternative in {@link PlustParser#statement}.
 * @param ctx the parse tree
 */
fn enter_ForStatement(&mut self, _ctx: &ForStatementContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code ForStatement}
 * labeled alternative in {@link PlustParser#statement}.
 * @param ctx the parse tree
 */
fn exit_ForStatement(&mut self, _ctx: &ForStatementContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code ReturnStatement}
 * labeled alternative in {@link PlustParser#statement}.
 * @param ctx the parse tree
 */
fn enter_ReturnStatement(&mut self, _ctx: &ReturnStatementContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code ReturnStatement}
 * labeled alternative in {@link PlustParser#statement}.
 * @param ctx the parse tree
 */
fn exit_ReturnStatement(&mut self, _ctx: &ReturnStatementContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code BlockStatement}
 * labeled alternative in {@link PlustParser#statement}.
 * @param ctx the parse tree
 */
fn enter_BlockStatement(&mut self, _ctx: &BlockStatementContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code BlockStatement}
 * labeled alternative in {@link PlustParser#statement}.
 * @param ctx the parse tree
 */
fn exit_BlockStatement(&mut self, _ctx: &BlockStatementContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code ExpressionStatement}
 * labeled alternative in {@link PlustParser#statement}.
 * @param ctx the parse tree
 */
fn enter_ExpressionStatement(&mut self, _ctx: &ExpressionStatementContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code ExpressionStatement}
 * labeled alternative in {@link PlustParser#statement}.
 * @param ctx the parse tree
 */
fn exit_ExpressionStatement(&mut self, _ctx: &ExpressionStatementContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code LogicalOrExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn enter_LogicalOrExpr(&mut self, _ctx: &LogicalOrExprContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code LogicalOrExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn exit_LogicalOrExpr(&mut self, _ctx: &LogicalOrExprContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code PropertyGetExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn enter_PropertyGetExpr(&mut self, _ctx: &PropertyGetExprContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code PropertyGetExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn exit_PropertyGetExpr(&mut self, _ctx: &PropertyGetExprContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code MulDivExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn enter_MulDivExpr(&mut self, _ctx: &MulDivExprContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code MulDivExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn exit_MulDivExpr(&mut self, _ctx: &MulDivExprContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code EqualityExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn enter_EqualityExpr(&mut self, _ctx: &EqualityExprContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code EqualityExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn exit_EqualityExpr(&mut self, _ctx: &EqualityExprContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code ComparisonExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn enter_ComparisonExpr(&mut self, _ctx: &ComparisonExprContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code ComparisonExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn exit_ComparisonExpr(&mut self, _ctx: &ComparisonExprContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code PrimaryExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn enter_PrimaryExpr(&mut self, _ctx: &PrimaryExprContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code PrimaryExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn exit_PrimaryExpr(&mut self, _ctx: &PrimaryExprContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code CallExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn enter_CallExpr(&mut self, _ctx: &CallExprContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code CallExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn exit_CallExpr(&mut self, _ctx: &CallExprContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code NotExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn enter_NotExpr(&mut self, _ctx: &NotExprContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code NotExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn exit_NotExpr(&mut self, _ctx: &NotExprContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code AddSubExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn enter_AddSubExpr(&mut self, _ctx: &AddSubExprContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code AddSubExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn exit_AddSubExpr(&mut self, _ctx: &AddSubExprContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code LogicalAndExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn enter_LogicalAndExpr(&mut self, _ctx: &LogicalAndExprContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code LogicalAndExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn exit_LogicalAndExpr(&mut self, _ctx: &LogicalAndExprContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code NegateExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn enter_NegateExpr(&mut self, _ctx: &NegateExprContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code NegateExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn exit_NegateExpr(&mut self, _ctx: &NegateExprContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code AssignExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn enter_AssignExpr(&mut self, _ctx: &AssignExprContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code AssignExpr}
 * labeled alternative in {@link PlustParser#expr}.
 * @param ctx the parse tree
 */
fn exit_AssignExpr(&mut self, _ctx: &AssignExprContext<'input>) { }
/**
 * Enter a parse tree produced by {@link PlustParser#arguments}.
 * @param ctx the parse tree
 */
fn enter_arguments(&mut self, _ctx: &ArgumentsContext<'input>) { }
/**
 * Exit a parse tree produced by {@link PlustParser#arguments}.
 * @param ctx the parse tree
 */
fn exit_arguments(&mut self, _ctx: &ArgumentsContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code IntLiteral}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn enter_IntLiteral(&mut self, _ctx: &IntLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code IntLiteral}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn exit_IntLiteral(&mut self, _ctx: &IntLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code FloatLiteral}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn enter_FloatLiteral(&mut self, _ctx: &FloatLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code FloatLiteral}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn exit_FloatLiteral(&mut self, _ctx: &FloatLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code StringLiteral}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn enter_StringLiteral(&mut self, _ctx: &StringLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code StringLiteral}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn exit_StringLiteral(&mut self, _ctx: &StringLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code TrueLiteral}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn enter_TrueLiteral(&mut self, _ctx: &TrueLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code TrueLiteral}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn exit_TrueLiteral(&mut self, _ctx: &TrueLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code FalseLiteral}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn enter_FalseLiteral(&mut self, _ctx: &FalseLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code FalseLiteral}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn exit_FalseLiteral(&mut self, _ctx: &FalseLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code NullLiteral}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn enter_NullLiteral(&mut self, _ctx: &NullLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code NullLiteral}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn exit_NullLiteral(&mut self, _ctx: &NullLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code VariablePrimary}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn enter_VariablePrimary(&mut self, _ctx: &VariablePrimaryContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code VariablePrimary}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn exit_VariablePrimary(&mut self, _ctx: &VariablePrimaryContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code ParenthesizedExpr}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn enter_ParenthesizedExpr(&mut self, _ctx: &ParenthesizedExprContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code ParenthesizedExpr}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn exit_ParenthesizedExpr(&mut self, _ctx: &ParenthesizedExprContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code ArrayLiteral}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn enter_ArrayLiteral(&mut self, _ctx: &ArrayLiteralContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code ArrayLiteral}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn exit_ArrayLiteral(&mut self, _ctx: &ArrayLiteralContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code MatchPrimary}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn enter_MatchPrimary(&mut self, _ctx: &MatchPrimaryContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code MatchPrimary}
 * labeled alternative in {@link PlustParser#primary}.
 * @param ctx the parse tree
 */
fn exit_MatchPrimary(&mut self, _ctx: &MatchPrimaryContext<'input>) { }
/**
 * Enter a parse tree produced by {@link PlustParser#matchExpr}.
 * @param ctx the parse tree
 */
fn enter_matchExpr(&mut self, _ctx: &MatchExprContext<'input>) { }
/**
 * Exit a parse tree produced by {@link PlustParser#matchExpr}.
 * @param ctx the parse tree
 */
fn exit_matchExpr(&mut self, _ctx: &MatchExprContext<'input>) { }
/**
 * Enter a parse tree produced by {@link PlustParser#matchCase}.
 * @param ctx the parse tree
 */
fn enter_matchCase(&mut self, _ctx: &MatchCaseContext<'input>) { }
/**
 * Exit a parse tree produced by {@link PlustParser#matchCase}.
 * @param ctx the parse tree
 */
fn exit_matchCase(&mut self, _ctx: &MatchCaseContext<'input>) { }
/**
 * Enter a parse tree produced by {@link PlustParser#pattern}.
 * @param ctx the parse tree
 */
fn enter_pattern(&mut self, _ctx: &PatternContext<'input>) { }
/**
 * Exit a parse tree produced by {@link PlustParser#pattern}.
 * @param ctx the parse tree
 */
fn exit_pattern(&mut self, _ctx: &PatternContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code IntPattern}
 * labeled alternative in {@link PlustParser#atomicPattern}.
 * @param ctx the parse tree
 */
fn enter_IntPattern(&mut self, _ctx: &IntPatternContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code IntPattern}
 * labeled alternative in {@link PlustParser#atomicPattern}.
 * @param ctx the parse tree
 */
fn exit_IntPattern(&mut self, _ctx: &IntPatternContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code FloatPattern}
 * labeled alternative in {@link PlustParser#atomicPattern}.
 * @param ctx the parse tree
 */
fn enter_FloatPattern(&mut self, _ctx: &FloatPatternContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code FloatPattern}
 * labeled alternative in {@link PlustParser#atomicPattern}.
 * @param ctx the parse tree
 */
fn exit_FloatPattern(&mut self, _ctx: &FloatPatternContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code StringPattern}
 * labeled alternative in {@link PlustParser#atomicPattern}.
 * @param ctx the parse tree
 */
fn enter_StringPattern(&mut self, _ctx: &StringPatternContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code StringPattern}
 * labeled alternative in {@link PlustParser#atomicPattern}.
 * @param ctx the parse tree
 */
fn exit_StringPattern(&mut self, _ctx: &StringPatternContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code TruePattern}
 * labeled alternative in {@link PlustParser#atomicPattern}.
 * @param ctx the parse tree
 */
fn enter_TruePattern(&mut self, _ctx: &TruePatternContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code TruePattern}
 * labeled alternative in {@link PlustParser#atomicPattern}.
 * @param ctx the parse tree
 */
fn exit_TruePattern(&mut self, _ctx: &TruePatternContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code FalsePattern}
 * labeled alternative in {@link PlustParser#atomicPattern}.
 * @param ctx the parse tree
 */
fn enter_FalsePattern(&mut self, _ctx: &FalsePatternContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code FalsePattern}
 * labeled alternative in {@link PlustParser#atomicPattern}.
 * @param ctx the parse tree
 */
fn exit_FalsePattern(&mut self, _ctx: &FalsePatternContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code NullPattern}
 * labeled alternative in {@link PlustParser#atomicPattern}.
 * @param ctx the parse tree
 */
fn enter_NullPattern(&mut self, _ctx: &NullPatternContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code NullPattern}
 * labeled alternative in {@link PlustParser#atomicPattern}.
 * @param ctx the parse tree
 */
fn exit_NullPattern(&mut self, _ctx: &NullPatternContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code DefaultPattern}
 * labeled alternative in {@link PlustParser#atomicPattern}.
 * @param ctx the parse tree
 */
fn enter_DefaultPattern(&mut self, _ctx: &DefaultPatternContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code DefaultPattern}
 * labeled alternative in {@link PlustParser#atomicPattern}.
 * @param ctx the parse tree
 */
fn exit_DefaultPattern(&mut self, _ctx: &DefaultPatternContext<'input>) { }
/**
 * Enter a parse tree produced by the {@code BindingPattern}
 * labeled alternative in {@link PlustParser#atomicPattern}.
 * @param ctx the parse tree
 */
fn enter_BindingPattern(&mut self, _ctx: &BindingPatternContext<'input>) { }
/**
 * Exit a parse tree produced by the {@code BindingPattern}
 * labeled alternative in {@link PlustParser#atomicPattern}.
 * @param ctx the parse tree
 */
fn exit_BindingPattern(&mut self, _ctx: &BindingPatternContext<'input>) { }

}

antlr4rust::coerce_from!{ 'input : PlustListener<'input> }


