// Generated from grammar/Plust.g4 by ANTLR 4.13.2

use super::plustparser::*;
use antlr4rust::tree::ParseTreeListener;

// A complete Visitor for a parse tree produced by PlustParser.

pub trait PlustBaseListener<'input>:
    ParseTreeListener<'input, PlustParserContextType> {

    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_importdecl(&mut self, _ctx: &ImportDeclContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_importdecl(&mut self, _ctx: &ImportDeclContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_program(&mut self, _ctx: &ProgramContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_program(&mut self, _ctx: &ProgramContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_module(&mut self, _ctx: &ModuleContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_module(&mut self, _ctx: &ModuleContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_gamedeclaration(&mut self, _ctx: &GameDeclarationContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_gamedeclaration(&mut self, _ctx: &GameDeclarationContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_setupphase(&mut self, _ctx: &SetupPhaseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_setupphase(&mut self, _ctx: &SetupPhaseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_inputphase(&mut self, _ctx: &InputPhaseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_inputphase(&mut self, _ctx: &InputPhaseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_rulesphase(&mut self, _ctx: &RulesPhaseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_rulesphase(&mut self, _ctx: &RulesPhaseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_playphase(&mut self, _ctx: &PlayPhaseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_playphase(&mut self, _ctx: &PlayPhaseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_endphase(&mut self, _ctx: &EndPhaseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_endphase(&mut self, _ctx: &EndPhaseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_functiondeclaration(&mut self, _ctx: &FunctionDeclarationContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_functiondeclaration(&mut self, _ctx: &FunctionDeclarationContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_parameters(&mut self, _ctx: &ParametersContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_parameters(&mut self, _ctx: &ParametersContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_block(&mut self, _ctx: &BlockContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_block(&mut self, _ctx: &BlockContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_varstatement(&mut self, _ctx: &VarStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_varstatement(&mut self, _ctx: &VarStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_ifstatement(&mut self, _ctx: &IfStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_ifstatement(&mut self, _ctx: &IfStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_whilestatement(&mut self, _ctx: &WhileStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_whilestatement(&mut self, _ctx: &WhileStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_forstatement(&mut self, _ctx: &ForStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_forstatement(&mut self, _ctx: &ForStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_returnstatement(&mut self, _ctx: &ReturnStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_returnstatement(&mut self, _ctx: &ReturnStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_blockstatement(&mut self, _ctx: &BlockStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_blockstatement(&mut self, _ctx: &BlockStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_expressionstatement(&mut self, _ctx: &ExpressionStatementContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_expressionstatement(&mut self, _ctx: &ExpressionStatementContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_logicalorexpr(&mut self, _ctx: &LogicalOrExprContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_logicalorexpr(&mut self, _ctx: &LogicalOrExprContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_propertygetexpr(&mut self, _ctx: &PropertyGetExprContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_propertygetexpr(&mut self, _ctx: &PropertyGetExprContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_muldivexpr(&mut self, _ctx: &MulDivExprContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_muldivexpr(&mut self, _ctx: &MulDivExprContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_equalityexpr(&mut self, _ctx: &EqualityExprContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_equalityexpr(&mut self, _ctx: &EqualityExprContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_comparisonexpr(&mut self, _ctx: &ComparisonExprContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_comparisonexpr(&mut self, _ctx: &ComparisonExprContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_primaryexpr(&mut self, _ctx: &PrimaryExprContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_primaryexpr(&mut self, _ctx: &PrimaryExprContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_callexpr(&mut self, _ctx: &CallExprContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_callexpr(&mut self, _ctx: &CallExprContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_notexpr(&mut self, _ctx: &NotExprContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_notexpr(&mut self, _ctx: &NotExprContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_addsubexpr(&mut self, _ctx: &AddSubExprContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_addsubexpr(&mut self, _ctx: &AddSubExprContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_logicalandexpr(&mut self, _ctx: &LogicalAndExprContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_logicalandexpr(&mut self, _ctx: &LogicalAndExprContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_negateexpr(&mut self, _ctx: &NegateExprContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_negateexpr(&mut self, _ctx: &NegateExprContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_assignexpr(&mut self, _ctx: &AssignExprContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_assignexpr(&mut self, _ctx: &AssignExprContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_arguments(&mut self, _ctx: &ArgumentsContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_arguments(&mut self, _ctx: &ArgumentsContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_intliteral(&mut self, _ctx: &IntLiteralContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_intliteral(&mut self, _ctx: &IntLiteralContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_floatliteral(&mut self, _ctx: &FloatLiteralContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_floatliteral(&mut self, _ctx: &FloatLiteralContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_stringliteral(&mut self, _ctx: &StringLiteralContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_stringliteral(&mut self, _ctx: &StringLiteralContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_trueliteral(&mut self, _ctx: &TrueLiteralContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_trueliteral(&mut self, _ctx: &TrueLiteralContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_falseliteral(&mut self, _ctx: &FalseLiteralContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_falseliteral(&mut self, _ctx: &FalseLiteralContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_nullliteral(&mut self, _ctx: &NullLiteralContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_nullliteral(&mut self, _ctx: &NullLiteralContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_variableprimary(&mut self, _ctx: &VariablePrimaryContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_variableprimary(&mut self, _ctx: &VariablePrimaryContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_parenthesizedexpr(&mut self, _ctx: &ParenthesizedExprContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_parenthesizedexpr(&mut self, _ctx: &ParenthesizedExprContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_arrayliteral(&mut self, _ctx: &ArrayLiteralContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_arrayliteral(&mut self, _ctx: &ArrayLiteralContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_matchprimary(&mut self, _ctx: &MatchPrimaryContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_matchprimary(&mut self, _ctx: &MatchPrimaryContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_matchexpr(&mut self, _ctx: &MatchExprContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_matchexpr(&mut self, _ctx: &MatchExprContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_matchcase(&mut self, _ctx: &MatchCaseContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_matchcase(&mut self, _ctx: &MatchCaseContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_pattern(&mut self, _ctx: &PatternContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_pattern(&mut self, _ctx: &PatternContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_intpattern(&mut self, _ctx: &IntPatternContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_intpattern(&mut self, _ctx: &IntPatternContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_floatpattern(&mut self, _ctx: &FloatPatternContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_floatpattern(&mut self, _ctx: &FloatPatternContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_stringpattern(&mut self, _ctx: &StringPatternContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_stringpattern(&mut self, _ctx: &StringPatternContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_truepattern(&mut self, _ctx: &TruePatternContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_truepattern(&mut self, _ctx: &TruePatternContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_falsepattern(&mut self, _ctx: &FalsePatternContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_falsepattern(&mut self, _ctx: &FalsePatternContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_nullpattern(&mut self, _ctx: &NullPatternContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_nullpattern(&mut self, _ctx: &NullPatternContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_defaultpattern(&mut self, _ctx: &DefaultPatternContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_defaultpattern(&mut self, _ctx: &DefaultPatternContext<'input>) {}


    /**
     * Enter a parse tree produced by \{@link PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn enter_bindingpattern(&mut self, _ctx: &BindingPatternContext<'input>) {}
    /**
     * Exit a parse tree produced by \{@link  PlustBaseParser#s}.
     * @param ctx the parse tree
     */
    fn exit_bindingpattern(&mut self, _ctx: &BindingPatternContext<'input>) {}


}