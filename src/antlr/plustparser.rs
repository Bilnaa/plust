// Generated from grammar/Plust.g4 by ANTLR 4.13.2
#![allow(dead_code)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(nonstandard_style)]
#![allow(unused_imports)]
#![allow(unused_mut)]
#![allow(unused_braces)]
#![allow(unused_parens)]
use antlr4rust::PredictionContextCache;
use antlr4rust::parser::{Parser, BaseParser, ParserRecog, ParserNodeType};
use antlr4rust::token_stream::TokenStream;
use antlr4rust::TokenSource;
use antlr4rust::parser_atn_simulator::ParserATNSimulator;
use antlr4rust::errors::*;
use antlr4rust::rule_context::{BaseRuleContext, CustomRuleContext, RuleContext};
use antlr4rust::recognizer::{Recognizer,Actions};
use antlr4rust::atn_deserializer::ATNDeserializer;
use antlr4rust::dfa::DFA;
use antlr4rust::atn::{ATN, INVALID_ALT};
use antlr4rust::error_strategy::{ErrorStrategy, DefaultErrorStrategy};
use antlr4rust::parser_rule_context::{BaseParserRuleContext, ParserRuleContext,cast,cast_mut};
use antlr4rust::tree::*;
use antlr4rust::token::{TOKEN_EOF,OwningToken,Token};
use antlr4rust::int_stream::EOF;
use antlr4rust::vocabulary::{Vocabulary,VocabularyImpl};
use antlr4rust::token_factory::{CommonTokenFactory,TokenFactory, TokenAware};
use super::plustlistener::*;
use antlr4rust::lazy_static;
use antlr4rust::{TidAble,TidExt};

use std::marker::PhantomData;
use std::sync::Arc;
use std::rc::Rc;
use std::convert::TryFrom;
use std::cell::RefCell;
use std::ops::{DerefMut, Deref};
use std::borrow::{Borrow,BorrowMut};
use std::any::{Any,TypeId};

const _: () = {
    assert!(
        antlr4rust::const_check::version("0", "6"),
        "Incompatible version: either switch to v0.6 or regenerate with this version"
    );
};

		pub const Plust_FLOAT:i32=1; 
		pub const Plust_INT:i32=2; 
		pub const Plust_STRING:i32=3; 
		pub const Plust_LINE_COMMENT:i32=4; 
		pub const Plust_WS:i32=5; 
		pub const Plust_TRUE:i32=6; 
		pub const Plust_FALSE:i32=7; 
		pub const Plust_NULL:i32=8; 
		pub const Plust_AND:i32=9; 
		pub const Plust_OR:i32=10; 
		pub const Plust_IF:i32=11; 
		pub const Plust_ELSE:i32=12; 
		pub const Plust_FUN:i32=13; 
		pub const Plust_VAR:i32=14; 
		pub const Plust_WHILE:i32=15; 
		pub const Plust_FOR:i32=16; 
		pub const Plust_IN:i32=17; 
		pub const Plust_NOT:i32=18; 
		pub const Plust_RETURN:i32=19; 
		pub const Plust_IMPORT:i32=20; 
		pub const Plust_MATCH:i32=21; 
		pub const Plust_CASE:i32=22; 
		pub const Plust_UNDERSCORE:i32=23; 
		pub const Plust_GAME:i32=24; 
		pub const Plust_SETUP:i32=25; 
		pub const Plust_INPUT:i32=26; 
		pub const Plust_RULES:i32=27; 
		pub const Plust_PLAY:i32=28; 
		pub const Plust_END:i32=29; 
		pub const Plust_FAT_ARROW:i32=30; 
		pub const Plust_EQUAL_EQUAL:i32=31; 
		pub const Plust_BANG_EQUAL:i32=32; 
		pub const Plust_LESS_EQUAL:i32=33; 
		pub const Plust_GREATER_EQUAL:i32=34; 
		pub const Plust_EQUAL:i32=35; 
		pub const Plust_LESS:i32=36; 
		pub const Plust_GREATER:i32=37; 
		pub const Plust_LEFT_PAREN:i32=38; 
		pub const Plust_RIGHT_PAREN:i32=39; 
		pub const Plust_LEFT_BRACE:i32=40; 
		pub const Plust_RIGHT_BRACE:i32=41; 
		pub const Plust_LEFT_BRACKET:i32=42; 
		pub const Plust_RIGHT_BRACKET:i32=43; 
		pub const Plust_COMMA:i32=44; 
		pub const Plust_DOT:i32=45; 
		pub const Plust_SEMICOLON:i32=46; 
		pub const Plust_PERCENT:i32=47; 
		pub const Plust_PIPE:i32=48; 
		pub const Plust_PLUS:i32=49; 
		pub const Plust_MINUS:i32=50; 
		pub const Plust_STAR:i32=51; 
		pub const Plust_SLASH:i32=52; 
		pub const Plust_IDENTIFIER:i32=53;
	pub const Plust_EOF:i32=EOF;
	pub const RULE_importDecl:usize = 0; 
	pub const RULE_program:usize = 1; 
	pub const RULE_module:usize = 2; 
	pub const RULE_gameDeclaration:usize = 3; 
	pub const RULE_phase:usize = 4; 
	pub const RULE_functionDeclaration:usize = 5; 
	pub const RULE_parameters:usize = 6; 
	pub const RULE_block:usize = 7; 
	pub const RULE_statement:usize = 8; 
	pub const RULE_expr:usize = 9; 
	pub const RULE_arguments:usize = 10; 
	pub const RULE_primary:usize = 11; 
	pub const RULE_matchExpr:usize = 12; 
	pub const RULE_matchCase:usize = 13; 
	pub const RULE_pattern:usize = 14; 
	pub const RULE_atomicPattern:usize = 15;
	pub const ruleNames: [&'static str; 16] =  [
		"importDecl", "program", "module", "gameDeclaration", "phase", "functionDeclaration", 
		"parameters", "block", "statement", "expr", "arguments", "primary", "matchExpr", 
		"matchCase", "pattern", "atomicPattern"
	];


	pub const _LITERAL_NAMES: [Option<&'static str>;53] = [
		None, None, None, None, None, None, Some("'true'"), Some("'false'"), Some("'null'"), 
		Some("'and'"), Some("'or'"), Some("'if'"), Some("'else'"), Some("'fun'"), 
		Some("'var'"), Some("'while'"), Some("'for'"), Some("'in'"), Some("'not'"), 
		Some("'return'"), Some("'import'"), Some("'match'"), Some("'case'"), Some("'_'"), 
		Some("'game'"), Some("'setup'"), Some("'input'"), Some("'rules'"), Some("'play'"), 
		Some("'end'"), Some("'=>'"), Some("'=='"), Some("'!='"), Some("'<='"), 
		Some("'>='"), Some("'='"), Some("'<'"), Some("'>'"), Some("'('"), Some("')'"), 
		Some("'{'"), Some("'}'"), Some("'['"), Some("']'"), Some("','"), Some("'.'"), 
		Some("';'"), Some("'%'"), Some("'|'"), Some("'+'"), Some("'-'"), Some("'*'"), 
		Some("'/'")
	];
	pub const _SYMBOLIC_NAMES: [Option<&'static str>;54]  = [
		None, Some("FLOAT"), Some("INT"), Some("STRING"), Some("LINE_COMMENT"), 
		Some("WS"), Some("TRUE"), Some("FALSE"), Some("NULL"), Some("AND"), Some("OR"), 
		Some("IF"), Some("ELSE"), Some("FUN"), Some("VAR"), Some("WHILE"), Some("FOR"), 
		Some("IN"), Some("NOT"), Some("RETURN"), Some("IMPORT"), Some("MATCH"), 
		Some("CASE"), Some("UNDERSCORE"), Some("GAME"), Some("SETUP"), Some("INPUT"), 
		Some("RULES"), Some("PLAY"), Some("END"), Some("FAT_ARROW"), Some("EQUAL_EQUAL"), 
		Some("BANG_EQUAL"), Some("LESS_EQUAL"), Some("GREATER_EQUAL"), Some("EQUAL"), 
		Some("LESS"), Some("GREATER"), Some("LEFT_PAREN"), Some("RIGHT_PAREN"), 
		Some("LEFT_BRACE"), Some("RIGHT_BRACE"), Some("LEFT_BRACKET"), Some("RIGHT_BRACKET"), 
		Some("COMMA"), Some("DOT"), Some("SEMICOLON"), Some("PERCENT"), Some("PIPE"), 
		Some("PLUS"), Some("MINUS"), Some("STAR"), Some("SLASH"), Some("IDENTIFIER")
	];
	lazy_static!{
	    static ref _shared_context_cache: Arc<PredictionContextCache> = Arc::new(PredictionContextCache::new());
		static ref VOCABULARY: Box<dyn Vocabulary> = Box::new(VocabularyImpl::new(_LITERAL_NAMES.iter(), _SYMBOLIC_NAMES.iter(), None));
	}


type BaseParserType<'input, I> =
	BaseParser<'input,PlustParserExt<'input>, I, PlustParserContextType , dyn PlustListener<'input> + 'input >;

type TokenType<'input> = <LocalTokenFactory<'input> as TokenFactory<'input>>::Tok;
pub type LocalTokenFactory<'input> = CommonTokenFactory;

pub type PlustTreeWalker<'input,'a> =
	ParseTreeWalker<'input, 'a, PlustParserContextType , dyn PlustListener<'input> + 'a>;

/// Parser for Plust grammar
pub struct PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	base:BaseParserType<'input,I>,
	interpreter:Rc<ParserATNSimulator>,
	_shared_context_cache: Box<PredictionContextCache>,
    pub err_handler: Box<dyn ErrorStrategy<'input,BaseParserType<'input,I> > >,
}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
    pub fn set_error_strategy(&mut self, strategy: Box<dyn ErrorStrategy<'input,BaseParserType<'input,I> > >) {
        self.err_handler = strategy
    }

    pub fn with_strategy(input: I, strategy: Box<dyn ErrorStrategy<'input,BaseParserType<'input,I> > >) -> Self {
		let interpreter = Rc::new(ParserATNSimulator::new(
			_ATN.clone(),
			_decision_to_DFA.clone(),
			_shared_context_cache.clone(),
		));
		Self {
			base: BaseParser::new_base_parser(
				input,
				Rc::clone(&interpreter),
				PlustParserExt{
					_pd: Default::default(),
				}
			),
			interpreter,
            _shared_context_cache: Box::new(PredictionContextCache::new()),
            err_handler: strategy,
        }
    }

}

type DynStrategy<'input,I> = Box<dyn ErrorStrategy<'input,BaseParserType<'input,I>> + 'input>;

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
    pub fn with_dyn_strategy(input: I) -> Self{
    	Self::with_strategy(input,Box::new(DefaultErrorStrategy::new()))
    }
}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
    pub fn new(input: I) -> Self{
    	Self::with_strategy(input,Box::new(DefaultErrorStrategy::new()))
    }
}

/// Trait for monomorphized trait object that corresponds to the nodes of parse tree generated for PlustParser
pub trait PlustParserContext<'input>:
	for<'x> Listenable<dyn PlustListener<'input> + 'x > + 
	ParserRuleContext<'input, TF=LocalTokenFactory<'input>, Ctx=PlustParserContextType>
{}

antlr4rust::coerce_from!{ 'input : PlustParserContext<'input> }

impl<'input> PlustParserContext<'input> for TerminalNode<'input,PlustParserContextType> {}
impl<'input> PlustParserContext<'input> for ErrorNode<'input,PlustParserContextType> {}

antlr4rust::tid! { impl<'input> TidAble<'input> for dyn PlustParserContext<'input> + 'input }

antlr4rust::tid! { impl<'input> TidAble<'input> for dyn PlustListener<'input> + 'input }

pub struct PlustParserContextType;
antlr4rust::tid!{PlustParserContextType}

impl<'input> ParserNodeType<'input> for PlustParserContextType{
	type TF = LocalTokenFactory<'input>;
	type Type = dyn PlustParserContext<'input> + 'input;
}

impl<'input, I> Deref for PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
    type Target = BaseParserType<'input,I>;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl<'input, I> DerefMut for PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

pub struct PlustParserExt<'input>{
	_pd: PhantomData<&'input str>,
}

impl<'input> PlustParserExt<'input>{
}
antlr4rust::tid! { PlustParserExt<'a> }

impl<'input> TokenAware<'input> for PlustParserExt<'input>{
	type TF = LocalTokenFactory<'input>;
}

impl<'input,I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>> ParserRecog<'input, BaseParserType<'input,I>> for PlustParserExt<'input>{}

impl<'input,I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>> Actions<'input, BaseParserType<'input,I>> for PlustParserExt<'input>{
	fn get_grammar_file_name(&self) -> & str{ "Plust.g4"}

   	fn get_rule_names(&self) -> &[& str] {&ruleNames}

   	fn get_vocabulary(&self) -> &dyn Vocabulary { &**VOCABULARY }
	fn sempred(_localctx: Option<&(dyn PlustParserContext<'input> + 'input)>, rule_index: i32, pred_index: i32,
			   recog:&mut BaseParserType<'input,I>
	)->bool{
		match rule_index {
					9 => PlustParser::<'input,I>::expr_sempred(_localctx.and_then(|x|x.downcast_ref()), pred_index, recog),
			_ => true
		}
	}
}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	fn expr_sempred(_localctx: Option<&ExprContext<'input>>, pred_index:i32,
						recog:&mut <Self as Deref>::Target
		) -> bool {
		match pred_index {
				0=>{
					recog.precpred(None, 8)
				}
				1=>{
					recog.precpred(None, 7)
				}
				2=>{
					recog.precpred(None, 6)
				}
				3=>{
					recog.precpred(None, 5)
				}
				4=>{
					recog.precpred(None, 4)
				}
				5=>{
					recog.precpred(None, 3)
				}
				6=>{
					recog.precpred(None, 2)
				}
				7=>{
					recog.precpred(None, 12)
				}
				8=>{
					recog.precpred(None, 11)
				}
			_ => true
		}
	}
}
//------------------- importDecl ----------------
pub type ImportDeclContextAll<'input> = ImportDeclContext<'input>;


pub type ImportDeclContext<'input> = BaseParserRuleContext<'input,ImportDeclContextExt<'input>>;

#[derive(Clone)]
pub struct ImportDeclContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> PlustParserContext<'input> for ImportDeclContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for ImportDeclContext<'input>{
		fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_importDecl(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_importDecl(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for ImportDeclContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_importDecl }
	//fn type_rule_index() -> usize where Self: Sized { RULE_importDecl }
}
antlr4rust::tid!{ImportDeclContextExt<'a>}

impl<'input> ImportDeclContextExt<'input>{
	fn new(parent: Option<Rc<dyn PlustParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<ImportDeclContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ImportDeclContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait ImportDeclContextAttrs<'input>: PlustParserContext<'input> + BorrowMut<ImportDeclContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token IMPORT
/// Returns `None` if there is no child corresponding to token IMPORT
fn IMPORT(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_IMPORT, 0)
}
/// Retrieves first TerminalNode corresponding to token STRING
/// Returns `None` if there is no child corresponding to token STRING
fn STRING(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_STRING, 0)
}
/// Retrieves first TerminalNode corresponding to token SEMICOLON
/// Returns `None` if there is no child corresponding to token SEMICOLON
fn SEMICOLON(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_SEMICOLON, 0)
}

}

impl<'input> ImportDeclContextAttrs<'input> for ImportDeclContext<'input>{}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn importDecl(&mut self,)
	-> Result<Rc<ImportDeclContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ImportDeclContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 0, RULE_importDecl);
        let mut _localctx: Rc<ImportDeclContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(32);
			recog.base.match_token(Plust_IMPORT,&mut recog.err_handler)?;

			recog.base.set_state(33);
			recog.base.match_token(Plust_STRING,&mut recog.err_handler)?;

			recog.base.set_state(34);
			recog.base.match_token(Plust_SEMICOLON,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- program ----------------
pub type ProgramContextAll<'input> = ProgramContext<'input>;


pub type ProgramContext<'input> = BaseParserRuleContext<'input,ProgramContextExt<'input>>;

#[derive(Clone)]
pub struct ProgramContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> PlustParserContext<'input> for ProgramContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for ProgramContext<'input>{
		fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_program(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_program(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for ProgramContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_program }
	//fn type_rule_index() -> usize where Self: Sized { RULE_program }
}
antlr4rust::tid!{ProgramContextExt<'a>}

impl<'input> ProgramContextExt<'input>{
	fn new(parent: Option<Rc<dyn PlustParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<ProgramContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ProgramContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait ProgramContextAttrs<'input>: PlustParserContext<'input> + BorrowMut<ProgramContextExt<'input>>{

fn gameDeclaration(&self) -> Option<Rc<GameDeclarationContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves first TerminalNode corresponding to token EOF
/// Returns `None` if there is no child corresponding to token EOF
fn EOF(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_EOF, 0)
}
fn importDecl_all(&self) ->  Vec<Rc<ImportDeclContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn importDecl(&self, i: usize) -> Option<Rc<ImportDeclContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn functionDeclaration_all(&self) ->  Vec<Rc<FunctionDeclarationContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn functionDeclaration(&self, i: usize) -> Option<Rc<FunctionDeclarationContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}

}

impl<'input> ProgramContextAttrs<'input> for ProgramContext<'input>{}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn program(&mut self,)
	-> Result<Rc<ProgramContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ProgramContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 2, RULE_program);
        let mut _localctx: Rc<ProgramContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(39);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while _la==Plust_IMPORT {
				{
				{
				/*InvokeRule importDecl*/
				recog.base.set_state(36);
				recog.importDecl()?;

				}
				}
				recog.base.set_state(41);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			/*InvokeRule gameDeclaration*/
			recog.base.set_state(42);
			recog.gameDeclaration()?;

			recog.base.set_state(46);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while _la==Plust_FUN {
				{
				{
				/*InvokeRule functionDeclaration*/
				recog.base.set_state(43);
				recog.functionDeclaration()?;

				}
				}
				recog.base.set_state(48);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			recog.base.set_state(49);
			recog.base.match_token(Plust_EOF,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- module ----------------
pub type ModuleContextAll<'input> = ModuleContext<'input>;


pub type ModuleContext<'input> = BaseParserRuleContext<'input,ModuleContextExt<'input>>;

#[derive(Clone)]
pub struct ModuleContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> PlustParserContext<'input> for ModuleContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for ModuleContext<'input>{
		fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_module(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_module(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for ModuleContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_module }
	//fn type_rule_index() -> usize where Self: Sized { RULE_module }
}
antlr4rust::tid!{ModuleContextExt<'a>}

impl<'input> ModuleContextExt<'input>{
	fn new(parent: Option<Rc<dyn PlustParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<ModuleContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ModuleContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait ModuleContextAttrs<'input>: PlustParserContext<'input> + BorrowMut<ModuleContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token EOF
/// Returns `None` if there is no child corresponding to token EOF
fn EOF(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_EOF, 0)
}
fn importDecl_all(&self) ->  Vec<Rc<ImportDeclContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn importDecl(&self, i: usize) -> Option<Rc<ImportDeclContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
fn functionDeclaration_all(&self) ->  Vec<Rc<FunctionDeclarationContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn functionDeclaration(&self, i: usize) -> Option<Rc<FunctionDeclarationContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}

}

impl<'input> ModuleContextAttrs<'input> for ModuleContext<'input>{}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn module(&mut self,)
	-> Result<Rc<ModuleContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ModuleContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 4, RULE_module);
        let mut _localctx: Rc<ModuleContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(54);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while _la==Plust_IMPORT {
				{
				{
				/*InvokeRule importDecl*/
				recog.base.set_state(51);
				recog.importDecl()?;

				}
				}
				recog.base.set_state(56);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			recog.base.set_state(60);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while _la==Plust_FUN {
				{
				{
				/*InvokeRule functionDeclaration*/
				recog.base.set_state(57);
				recog.functionDeclaration()?;

				}
				}
				recog.base.set_state(62);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			recog.base.set_state(63);
			recog.base.match_token(Plust_EOF,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- gameDeclaration ----------------
pub type GameDeclarationContextAll<'input> = GameDeclarationContext<'input>;


pub type GameDeclarationContext<'input> = BaseParserRuleContext<'input,GameDeclarationContextExt<'input>>;

#[derive(Clone)]
pub struct GameDeclarationContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> PlustParserContext<'input> for GameDeclarationContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for GameDeclarationContext<'input>{
		fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_gameDeclaration(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_gameDeclaration(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for GameDeclarationContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_gameDeclaration }
	//fn type_rule_index() -> usize where Self: Sized { RULE_gameDeclaration }
}
antlr4rust::tid!{GameDeclarationContextExt<'a>}

impl<'input> GameDeclarationContextExt<'input>{
	fn new(parent: Option<Rc<dyn PlustParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<GameDeclarationContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,GameDeclarationContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait GameDeclarationContextAttrs<'input>: PlustParserContext<'input> + BorrowMut<GameDeclarationContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token GAME
/// Returns `None` if there is no child corresponding to token GAME
fn GAME(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_GAME, 0)
}
/// Retrieves first TerminalNode corresponding to token IDENTIFIER
/// Returns `None` if there is no child corresponding to token IDENTIFIER
fn IDENTIFIER(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_IDENTIFIER, 0)
}
/// Retrieves first TerminalNode corresponding to token LEFT_BRACE
/// Returns `None` if there is no child corresponding to token LEFT_BRACE
fn LEFT_BRACE(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_LEFT_BRACE, 0)
}
/// Retrieves first TerminalNode corresponding to token RIGHT_BRACE
/// Returns `None` if there is no child corresponding to token RIGHT_BRACE
fn RIGHT_BRACE(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_RIGHT_BRACE, 0)
}
fn phase_all(&self) ->  Vec<Rc<PhaseContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn phase(&self, i: usize) -> Option<Rc<PhaseContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}

}

impl<'input> GameDeclarationContextAttrs<'input> for GameDeclarationContext<'input>{}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn gameDeclaration(&mut self,)
	-> Result<Rc<GameDeclarationContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = GameDeclarationContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 6, RULE_gameDeclaration);
        let mut _localctx: Rc<GameDeclarationContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(65);
			recog.base.match_token(Plust_GAME,&mut recog.err_handler)?;

			recog.base.set_state(66);
			recog.base.match_token(Plust_IDENTIFIER,&mut recog.err_handler)?;

			recog.base.set_state(67);
			recog.base.match_token(Plust_LEFT_BRACE,&mut recog.err_handler)?;

			recog.base.set_state(71);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while (((_la) & !0x3f) == 0 && ((1usize << _la) & 1040187392) != 0) {
				{
				{
				/*InvokeRule phase*/
				recog.base.set_state(68);
				recog.phase()?;

				}
				}
				recog.base.set_state(73);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			recog.base.set_state(74);
			recog.base.match_token(Plust_RIGHT_BRACE,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- phase ----------------
#[derive(Debug)]
pub enum PhaseContextAll<'input>{
	RulesPhaseContext(RulesPhaseContext<'input>),
	PlayPhaseContext(PlayPhaseContext<'input>),
	SetupPhaseContext(SetupPhaseContext<'input>),
	EndPhaseContext(EndPhaseContext<'input>),
	InputPhaseContext(InputPhaseContext<'input>),
Error(PhaseContext<'input>)
}
antlr4rust::tid!{PhaseContextAll<'a>}

impl<'input> antlr4rust::parser_rule_context::DerefSeal for PhaseContextAll<'input>{}

impl<'input> PlustParserContext<'input> for PhaseContextAll<'input>{}

impl<'input> Deref for PhaseContextAll<'input>{
	type Target = dyn PhaseContextAttrs<'input> + 'input;
	fn deref(&self) -> &Self::Target{
		use PhaseContextAll::*;
		match self{
			RulesPhaseContext(inner) => inner,
			PlayPhaseContext(inner) => inner,
			SetupPhaseContext(inner) => inner,
			EndPhaseContext(inner) => inner,
			InputPhaseContext(inner) => inner,
Error(inner) => inner
		}
	}
}
impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for PhaseContextAll<'input>{
    fn enter(&self, listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> { self.deref().enter(listener) }
    fn exit(&self, listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> { self.deref().exit(listener) }
}



pub type PhaseContext<'input> = BaseParserRuleContext<'input,PhaseContextExt<'input>>;

#[derive(Clone)]
pub struct PhaseContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> PlustParserContext<'input> for PhaseContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for PhaseContext<'input>{
}

impl<'input> CustomRuleContext<'input> for PhaseContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_phase }
	//fn type_rule_index() -> usize where Self: Sized { RULE_phase }
}
antlr4rust::tid!{PhaseContextExt<'a>}

impl<'input> PhaseContextExt<'input>{
	fn new(parent: Option<Rc<dyn PlustParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<PhaseContextAll<'input>> {
		Rc::new(
		PhaseContextAll::Error(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,PhaseContextExt{

				ph:PhantomData
			}),
		)
		)
	}
}

pub trait PhaseContextAttrs<'input>: PlustParserContext<'input> + BorrowMut<PhaseContextExt<'input>>{


}

impl<'input> PhaseContextAttrs<'input> for PhaseContext<'input>{}

pub type RulesPhaseContext<'input> = BaseParserRuleContext<'input,RulesPhaseContextExt<'input>>;

pub trait RulesPhaseContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token RULES
	/// Returns `None` if there is no child corresponding to token RULES
	fn RULES(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_RULES, 0)
	}
	fn block(&self) -> Option<Rc<BlockContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
	/// Retrieves first TerminalNode corresponding to token LEFT_PAREN
	/// Returns `None` if there is no child corresponding to token LEFT_PAREN
	fn LEFT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_LEFT_PAREN, 0)
	}
	/// Retrieves first TerminalNode corresponding to token IDENTIFIER
	/// Returns `None` if there is no child corresponding to token IDENTIFIER
	fn IDENTIFIER(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_IDENTIFIER, 0)
	}
	/// Retrieves first TerminalNode corresponding to token RIGHT_PAREN
	/// Returns `None` if there is no child corresponding to token RIGHT_PAREN
	fn RIGHT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_RIGHT_PAREN, 0)
	}
}

impl<'input> RulesPhaseContextAttrs<'input> for RulesPhaseContext<'input>{}

pub struct RulesPhaseContextExt<'input>{
	base:PhaseContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{RulesPhaseContextExt<'a>}

impl<'input> PlustParserContext<'input> for RulesPhaseContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for RulesPhaseContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_RulesPhase(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for RulesPhaseContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_phase }
	//fn type_rule_index() -> usize where Self: Sized { RULE_phase }
}

impl<'input> Borrow<PhaseContextExt<'input>> for RulesPhaseContext<'input>{
	fn borrow(&self) -> &PhaseContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<PhaseContextExt<'input>> for RulesPhaseContext<'input>{
	fn borrow_mut(&mut self) -> &mut PhaseContextExt<'input> { &mut self.base }
}

impl<'input> PhaseContextAttrs<'input> for RulesPhaseContext<'input> {}

impl<'input> RulesPhaseContextExt<'input>{
	fn new(ctx: &dyn PhaseContextAttrs<'input>) -> Rc<PhaseContextAll<'input>>  {
		Rc::new(
			PhaseContextAll::RulesPhaseContext(
				BaseParserRuleContext::copy_from(ctx,RulesPhaseContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type PlayPhaseContext<'input> = BaseParserRuleContext<'input,PlayPhaseContextExt<'input>>;

pub trait PlayPhaseContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token PLAY
	/// Returns `None` if there is no child corresponding to token PLAY
	fn PLAY(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_PLAY, 0)
	}
	fn block(&self) -> Option<Rc<BlockContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
	/// Retrieves first TerminalNode corresponding to token LEFT_PAREN
	/// Returns `None` if there is no child corresponding to token LEFT_PAREN
	fn LEFT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_LEFT_PAREN, 0)
	}
	/// Retrieves first TerminalNode corresponding to token IDENTIFIER
	/// Returns `None` if there is no child corresponding to token IDENTIFIER
	fn IDENTIFIER(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_IDENTIFIER, 0)
	}
	/// Retrieves first TerminalNode corresponding to token RIGHT_PAREN
	/// Returns `None` if there is no child corresponding to token RIGHT_PAREN
	fn RIGHT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_RIGHT_PAREN, 0)
	}
}

impl<'input> PlayPhaseContextAttrs<'input> for PlayPhaseContext<'input>{}

pub struct PlayPhaseContextExt<'input>{
	base:PhaseContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{PlayPhaseContextExt<'a>}

impl<'input> PlustParserContext<'input> for PlayPhaseContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for PlayPhaseContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_PlayPhase(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for PlayPhaseContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_phase }
	//fn type_rule_index() -> usize where Self: Sized { RULE_phase }
}

impl<'input> Borrow<PhaseContextExt<'input>> for PlayPhaseContext<'input>{
	fn borrow(&self) -> &PhaseContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<PhaseContextExt<'input>> for PlayPhaseContext<'input>{
	fn borrow_mut(&mut self) -> &mut PhaseContextExt<'input> { &mut self.base }
}

impl<'input> PhaseContextAttrs<'input> for PlayPhaseContext<'input> {}

impl<'input> PlayPhaseContextExt<'input>{
	fn new(ctx: &dyn PhaseContextAttrs<'input>) -> Rc<PhaseContextAll<'input>>  {
		Rc::new(
			PhaseContextAll::PlayPhaseContext(
				BaseParserRuleContext::copy_from(ctx,PlayPhaseContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type SetupPhaseContext<'input> = BaseParserRuleContext<'input,SetupPhaseContextExt<'input>>;

pub trait SetupPhaseContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token SETUP
	/// Returns `None` if there is no child corresponding to token SETUP
	fn SETUP(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_SETUP, 0)
	}
	fn block(&self) -> Option<Rc<BlockContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
}

impl<'input> SetupPhaseContextAttrs<'input> for SetupPhaseContext<'input>{}

pub struct SetupPhaseContextExt<'input>{
	base:PhaseContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{SetupPhaseContextExt<'a>}

impl<'input> PlustParserContext<'input> for SetupPhaseContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for SetupPhaseContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_SetupPhase(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for SetupPhaseContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_phase }
	//fn type_rule_index() -> usize where Self: Sized { RULE_phase }
}

impl<'input> Borrow<PhaseContextExt<'input>> for SetupPhaseContext<'input>{
	fn borrow(&self) -> &PhaseContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<PhaseContextExt<'input>> for SetupPhaseContext<'input>{
	fn borrow_mut(&mut self) -> &mut PhaseContextExt<'input> { &mut self.base }
}

impl<'input> PhaseContextAttrs<'input> for SetupPhaseContext<'input> {}

impl<'input> SetupPhaseContextExt<'input>{
	fn new(ctx: &dyn PhaseContextAttrs<'input>) -> Rc<PhaseContextAll<'input>>  {
		Rc::new(
			PhaseContextAll::SetupPhaseContext(
				BaseParserRuleContext::copy_from(ctx,SetupPhaseContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type EndPhaseContext<'input> = BaseParserRuleContext<'input,EndPhaseContextExt<'input>>;

pub trait EndPhaseContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token END
	/// Returns `None` if there is no child corresponding to token END
	fn END(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_END, 0)
	}
	fn block(&self) -> Option<Rc<BlockContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
	/// Retrieves first TerminalNode corresponding to token LEFT_PAREN
	/// Returns `None` if there is no child corresponding to token LEFT_PAREN
	fn LEFT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_LEFT_PAREN, 0)
	}
	/// Retrieves first TerminalNode corresponding to token IDENTIFIER
	/// Returns `None` if there is no child corresponding to token IDENTIFIER
	fn IDENTIFIER(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_IDENTIFIER, 0)
	}
	/// Retrieves first TerminalNode corresponding to token RIGHT_PAREN
	/// Returns `None` if there is no child corresponding to token RIGHT_PAREN
	fn RIGHT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_RIGHT_PAREN, 0)
	}
}

impl<'input> EndPhaseContextAttrs<'input> for EndPhaseContext<'input>{}

pub struct EndPhaseContextExt<'input>{
	base:PhaseContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{EndPhaseContextExt<'a>}

impl<'input> PlustParserContext<'input> for EndPhaseContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for EndPhaseContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_EndPhase(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for EndPhaseContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_phase }
	//fn type_rule_index() -> usize where Self: Sized { RULE_phase }
}

impl<'input> Borrow<PhaseContextExt<'input>> for EndPhaseContext<'input>{
	fn borrow(&self) -> &PhaseContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<PhaseContextExt<'input>> for EndPhaseContext<'input>{
	fn borrow_mut(&mut self) -> &mut PhaseContextExt<'input> { &mut self.base }
}

impl<'input> PhaseContextAttrs<'input> for EndPhaseContext<'input> {}

impl<'input> EndPhaseContextExt<'input>{
	fn new(ctx: &dyn PhaseContextAttrs<'input>) -> Rc<PhaseContextAll<'input>>  {
		Rc::new(
			PhaseContextAll::EndPhaseContext(
				BaseParserRuleContext::copy_from(ctx,EndPhaseContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type InputPhaseContext<'input> = BaseParserRuleContext<'input,InputPhaseContextExt<'input>>;

pub trait InputPhaseContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token INPUT
	/// Returns `None` if there is no child corresponding to token INPUT
	fn INPUT(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_INPUT, 0)
	}
	fn block(&self) -> Option<Rc<BlockContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
}

impl<'input> InputPhaseContextAttrs<'input> for InputPhaseContext<'input>{}

pub struct InputPhaseContextExt<'input>{
	base:PhaseContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{InputPhaseContextExt<'a>}

impl<'input> PlustParserContext<'input> for InputPhaseContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for InputPhaseContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_InputPhase(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for InputPhaseContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_phase }
	//fn type_rule_index() -> usize where Self: Sized { RULE_phase }
}

impl<'input> Borrow<PhaseContextExt<'input>> for InputPhaseContext<'input>{
	fn borrow(&self) -> &PhaseContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<PhaseContextExt<'input>> for InputPhaseContext<'input>{
	fn borrow_mut(&mut self) -> &mut PhaseContextExt<'input> { &mut self.base }
}

impl<'input> PhaseContextAttrs<'input> for InputPhaseContext<'input> {}

impl<'input> InputPhaseContextExt<'input>{
	fn new(ctx: &dyn PhaseContextAttrs<'input>) -> Rc<PhaseContextAll<'input>>  {
		Rc::new(
			PhaseContextAll::InputPhaseContext(
				BaseParserRuleContext::copy_from(ctx,InputPhaseContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn phase(&mut self,)
	-> Result<Rc<PhaseContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = PhaseContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 8, RULE_phase);
        let mut _localctx: Rc<PhaseContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			recog.base.set_state(101);
			recog.err_handler.sync(&mut recog.base)?;
			match recog.base.input.la(1) {
			Plust_SETUP 
				=> {
					let tmp = SetupPhaseContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 1)?;
					_localctx = tmp;
					{
					recog.base.set_state(76);
					recog.base.match_token(Plust_SETUP,&mut recog.err_handler)?;

					/*InvokeRule block*/
					recog.base.set_state(77);
					recog.block()?;

					}
				}

			Plust_INPUT 
				=> {
					let tmp = InputPhaseContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 2)?;
					_localctx = tmp;
					{
					recog.base.set_state(78);
					recog.base.match_token(Plust_INPUT,&mut recog.err_handler)?;

					/*InvokeRule block*/
					recog.base.set_state(79);
					recog.block()?;

					}
				}

			Plust_RULES 
				=> {
					let tmp = RulesPhaseContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 3)?;
					_localctx = tmp;
					{
					recog.base.set_state(80);
					recog.base.match_token(Plust_RULES,&mut recog.err_handler)?;

					recog.base.set_state(84);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==Plust_LEFT_PAREN {
						{
						recog.base.set_state(81);
						recog.base.match_token(Plust_LEFT_PAREN,&mut recog.err_handler)?;

						recog.base.set_state(82);
						recog.base.match_token(Plust_IDENTIFIER,&mut recog.err_handler)?;

						recog.base.set_state(83);
						recog.base.match_token(Plust_RIGHT_PAREN,&mut recog.err_handler)?;

						}
					}

					/*InvokeRule block*/
					recog.base.set_state(86);
					recog.block()?;

					}
				}

			Plust_PLAY 
				=> {
					let tmp = PlayPhaseContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 4)?;
					_localctx = tmp;
					{
					recog.base.set_state(87);
					recog.base.match_token(Plust_PLAY,&mut recog.err_handler)?;

					recog.base.set_state(91);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==Plust_LEFT_PAREN {
						{
						recog.base.set_state(88);
						recog.base.match_token(Plust_LEFT_PAREN,&mut recog.err_handler)?;

						recog.base.set_state(89);
						recog.base.match_token(Plust_IDENTIFIER,&mut recog.err_handler)?;

						recog.base.set_state(90);
						recog.base.match_token(Plust_RIGHT_PAREN,&mut recog.err_handler)?;

						}
					}

					/*InvokeRule block*/
					recog.base.set_state(93);
					recog.block()?;

					}
				}

			Plust_END 
				=> {
					let tmp = EndPhaseContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 5)?;
					_localctx = tmp;
					{
					recog.base.set_state(94);
					recog.base.match_token(Plust_END,&mut recog.err_handler)?;

					recog.base.set_state(98);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==Plust_LEFT_PAREN {
						{
						recog.base.set_state(95);
						recog.base.match_token(Plust_LEFT_PAREN,&mut recog.err_handler)?;

						recog.base.set_state(96);
						recog.base.match_token(Plust_IDENTIFIER,&mut recog.err_handler)?;

						recog.base.set_state(97);
						recog.base.match_token(Plust_RIGHT_PAREN,&mut recog.err_handler)?;

						}
					}

					/*InvokeRule block*/
					recog.base.set_state(100);
					recog.block()?;

					}
				}

				_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- functionDeclaration ----------------
pub type FunctionDeclarationContextAll<'input> = FunctionDeclarationContext<'input>;


pub type FunctionDeclarationContext<'input> = BaseParserRuleContext<'input,FunctionDeclarationContextExt<'input>>;

#[derive(Clone)]
pub struct FunctionDeclarationContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> PlustParserContext<'input> for FunctionDeclarationContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for FunctionDeclarationContext<'input>{
		fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_functionDeclaration(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_functionDeclaration(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for FunctionDeclarationContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_functionDeclaration }
	//fn type_rule_index() -> usize where Self: Sized { RULE_functionDeclaration }
}
antlr4rust::tid!{FunctionDeclarationContextExt<'a>}

impl<'input> FunctionDeclarationContextExt<'input>{
	fn new(parent: Option<Rc<dyn PlustParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<FunctionDeclarationContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,FunctionDeclarationContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait FunctionDeclarationContextAttrs<'input>: PlustParserContext<'input> + BorrowMut<FunctionDeclarationContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token FUN
/// Returns `None` if there is no child corresponding to token FUN
fn FUN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_FUN, 0)
}
/// Retrieves first TerminalNode corresponding to token IDENTIFIER
/// Returns `None` if there is no child corresponding to token IDENTIFIER
fn IDENTIFIER(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_IDENTIFIER, 0)
}
/// Retrieves first TerminalNode corresponding to token LEFT_PAREN
/// Returns `None` if there is no child corresponding to token LEFT_PAREN
fn LEFT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_LEFT_PAREN, 0)
}
/// Retrieves first TerminalNode corresponding to token RIGHT_PAREN
/// Returns `None` if there is no child corresponding to token RIGHT_PAREN
fn RIGHT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_RIGHT_PAREN, 0)
}
fn block(&self) -> Option<Rc<BlockContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
fn parameters(&self) -> Option<Rc<ParametersContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}

}

impl<'input> FunctionDeclarationContextAttrs<'input> for FunctionDeclarationContext<'input>{}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn functionDeclaration(&mut self,)
	-> Result<Rc<FunctionDeclarationContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = FunctionDeclarationContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 10, RULE_functionDeclaration);
        let mut _localctx: Rc<FunctionDeclarationContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(103);
			recog.base.match_token(Plust_FUN,&mut recog.err_handler)?;

			recog.base.set_state(104);
			recog.base.match_token(Plust_IDENTIFIER,&mut recog.err_handler)?;

			recog.base.set_state(105);
			recog.base.match_token(Plust_LEFT_PAREN,&mut recog.err_handler)?;

			recog.base.set_state(107);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==Plust_IDENTIFIER {
				{
				/*InvokeRule parameters*/
				recog.base.set_state(106);
				recog.parameters()?;

				}
			}

			recog.base.set_state(109);
			recog.base.match_token(Plust_RIGHT_PAREN,&mut recog.err_handler)?;

			/*InvokeRule block*/
			recog.base.set_state(110);
			recog.block()?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- parameters ----------------
pub type ParametersContextAll<'input> = ParametersContext<'input>;


pub type ParametersContext<'input> = BaseParserRuleContext<'input,ParametersContextExt<'input>>;

#[derive(Clone)]
pub struct ParametersContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> PlustParserContext<'input> for ParametersContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for ParametersContext<'input>{
		fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_parameters(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_parameters(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for ParametersContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_parameters }
	//fn type_rule_index() -> usize where Self: Sized { RULE_parameters }
}
antlr4rust::tid!{ParametersContextExt<'a>}

impl<'input> ParametersContextExt<'input>{
	fn new(parent: Option<Rc<dyn PlustParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<ParametersContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ParametersContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait ParametersContextAttrs<'input>: PlustParserContext<'input> + BorrowMut<ParametersContextExt<'input>>{

/// Retrieves all `TerminalNode`s corresponding to token IDENTIFIER in current rule
fn IDENTIFIER_all(&self) -> Vec<Rc<TerminalNode<'input,PlustParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token IDENTIFIER, starting from 0.
/// Returns `None` if number of children corresponding to token IDENTIFIER is less or equal than `i`.
fn IDENTIFIER(&self, i: usize) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_IDENTIFIER, i)
}
/// Retrieves all `TerminalNode`s corresponding to token COMMA in current rule
fn COMMA_all(&self) -> Vec<Rc<TerminalNode<'input,PlustParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token COMMA, starting from 0.
/// Returns `None` if number of children corresponding to token COMMA is less or equal than `i`.
fn COMMA(&self, i: usize) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_COMMA, i)
}

}

impl<'input> ParametersContextAttrs<'input> for ParametersContext<'input>{}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn parameters(&mut self,)
	-> Result<Rc<ParametersContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ParametersContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 12, RULE_parameters);
        let mut _localctx: Rc<ParametersContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(112);
			recog.base.match_token(Plust_IDENTIFIER,&mut recog.err_handler)?;

			recog.base.set_state(117);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while _la==Plust_COMMA {
				{
				{
				recog.base.set_state(113);
				recog.base.match_token(Plust_COMMA,&mut recog.err_handler)?;

				recog.base.set_state(114);
				recog.base.match_token(Plust_IDENTIFIER,&mut recog.err_handler)?;

				}
				}
				recog.base.set_state(119);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- block ----------------
pub type BlockContextAll<'input> = BlockContext<'input>;


pub type BlockContext<'input> = BaseParserRuleContext<'input,BlockContextExt<'input>>;

#[derive(Clone)]
pub struct BlockContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> PlustParserContext<'input> for BlockContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for BlockContext<'input>{
		fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_block(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_block(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for BlockContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_block }
	//fn type_rule_index() -> usize where Self: Sized { RULE_block }
}
antlr4rust::tid!{BlockContextExt<'a>}

impl<'input> BlockContextExt<'input>{
	fn new(parent: Option<Rc<dyn PlustParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<BlockContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,BlockContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait BlockContextAttrs<'input>: PlustParserContext<'input> + BorrowMut<BlockContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token LEFT_BRACE
/// Returns `None` if there is no child corresponding to token LEFT_BRACE
fn LEFT_BRACE(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_LEFT_BRACE, 0)
}
/// Retrieves first TerminalNode corresponding to token RIGHT_BRACE
/// Returns `None` if there is no child corresponding to token RIGHT_BRACE
fn RIGHT_BRACE(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_RIGHT_BRACE, 0)
}
fn statement_all(&self) ->  Vec<Rc<StatementContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn statement(&self, i: usize) -> Option<Rc<StatementContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}

}

impl<'input> BlockContextAttrs<'input> for BlockContext<'input>{}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn block(&mut self,)
	-> Result<Rc<BlockContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = BlockContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 14, RULE_block);
        let mut _localctx: Rc<BlockContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(120);
			recog.base.match_token(Plust_LEFT_BRACE,&mut recog.err_handler)?;

			recog.base.set_state(124);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while (((_la) & !0x3f) == 0 && ((1usize << _la) & 3000782) != 0) || ((((_la - 38)) & !0x3f) == 0 && ((1usize << (_la - 38)) & 36885) != 0) {
				{
				{
				/*InvokeRule statement*/
				recog.base.set_state(121);
				recog.statement()?;

				}
				}
				recog.base.set_state(126);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			recog.base.set_state(127);
			recog.base.match_token(Plust_RIGHT_BRACE,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- statement ----------------
#[derive(Debug)]
pub enum StatementContextAll<'input>{
	IfStatementContext(IfStatementContext<'input>),
	ExpressionStatementContext(ExpressionStatementContext<'input>),
	ReturnStatementContext(ReturnStatementContext<'input>),
	VarStatementContext(VarStatementContext<'input>),
	BlockStatementContext(BlockStatementContext<'input>),
	WhileStatementContext(WhileStatementContext<'input>),
	ForStatementContext(ForStatementContext<'input>),
Error(StatementContext<'input>)
}
antlr4rust::tid!{StatementContextAll<'a>}

impl<'input> antlr4rust::parser_rule_context::DerefSeal for StatementContextAll<'input>{}

impl<'input> PlustParserContext<'input> for StatementContextAll<'input>{}

impl<'input> Deref for StatementContextAll<'input>{
	type Target = dyn StatementContextAttrs<'input> + 'input;
	fn deref(&self) -> &Self::Target{
		use StatementContextAll::*;
		match self{
			IfStatementContext(inner) => inner,
			ExpressionStatementContext(inner) => inner,
			ReturnStatementContext(inner) => inner,
			VarStatementContext(inner) => inner,
			BlockStatementContext(inner) => inner,
			WhileStatementContext(inner) => inner,
			ForStatementContext(inner) => inner,
Error(inner) => inner
		}
	}
}
impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for StatementContextAll<'input>{
    fn enter(&self, listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> { self.deref().enter(listener) }
    fn exit(&self, listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> { self.deref().exit(listener) }
}



pub type StatementContext<'input> = BaseParserRuleContext<'input,StatementContextExt<'input>>;

#[derive(Clone)]
pub struct StatementContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> PlustParserContext<'input> for StatementContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for StatementContext<'input>{
}

impl<'input> CustomRuleContext<'input> for StatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_statement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_statement }
}
antlr4rust::tid!{StatementContextExt<'a>}

impl<'input> StatementContextExt<'input>{
	fn new(parent: Option<Rc<dyn PlustParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<StatementContextAll<'input>> {
		Rc::new(
		StatementContextAll::Error(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,StatementContextExt{

				ph:PhantomData
			}),
		)
		)
	}
}

pub trait StatementContextAttrs<'input>: PlustParserContext<'input> + BorrowMut<StatementContextExt<'input>>{


}

impl<'input> StatementContextAttrs<'input> for StatementContext<'input>{}

pub type IfStatementContext<'input> = BaseParserRuleContext<'input,IfStatementContextExt<'input>>;

pub trait IfStatementContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token IF
	/// Returns `None` if there is no child corresponding to token IF
	fn IF(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_IF, 0)
	}
	/// Retrieves first TerminalNode corresponding to token LEFT_PAREN
	/// Returns `None` if there is no child corresponding to token LEFT_PAREN
	fn LEFT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_LEFT_PAREN, 0)
	}
	fn expr(&self) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
	/// Retrieves first TerminalNode corresponding to token RIGHT_PAREN
	/// Returns `None` if there is no child corresponding to token RIGHT_PAREN
	fn RIGHT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_RIGHT_PAREN, 0)
	}
	fn statement_all(&self) ->  Vec<Rc<StatementContextAll<'input>>> where Self:Sized{
		self.children_of_type()
	}
	fn statement(&self, i: usize) -> Option<Rc<StatementContextAll<'input>>> where Self:Sized{
		self.child_of_type(i)
	}
	/// Retrieves first TerminalNode corresponding to token ELSE
	/// Returns `None` if there is no child corresponding to token ELSE
	fn ELSE(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_ELSE, 0)
	}
}

impl<'input> IfStatementContextAttrs<'input> for IfStatementContext<'input>{}

pub struct IfStatementContextExt<'input>{
	base:StatementContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{IfStatementContextExt<'a>}

impl<'input> PlustParserContext<'input> for IfStatementContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for IfStatementContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_IfStatement(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for IfStatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_statement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_statement }
}

impl<'input> Borrow<StatementContextExt<'input>> for IfStatementContext<'input>{
	fn borrow(&self) -> &StatementContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<StatementContextExt<'input>> for IfStatementContext<'input>{
	fn borrow_mut(&mut self) -> &mut StatementContextExt<'input> { &mut self.base }
}

impl<'input> StatementContextAttrs<'input> for IfStatementContext<'input> {}

impl<'input> IfStatementContextExt<'input>{
	fn new(ctx: &dyn StatementContextAttrs<'input>) -> Rc<StatementContextAll<'input>>  {
		Rc::new(
			StatementContextAll::IfStatementContext(
				BaseParserRuleContext::copy_from(ctx,IfStatementContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type ExpressionStatementContext<'input> = BaseParserRuleContext<'input,ExpressionStatementContextExt<'input>>;

pub trait ExpressionStatementContextAttrs<'input>: PlustParserContext<'input>{
	fn expr(&self) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
	/// Retrieves first TerminalNode corresponding to token SEMICOLON
	/// Returns `None` if there is no child corresponding to token SEMICOLON
	fn SEMICOLON(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_SEMICOLON, 0)
	}
}

impl<'input> ExpressionStatementContextAttrs<'input> for ExpressionStatementContext<'input>{}

pub struct ExpressionStatementContextExt<'input>{
	base:StatementContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{ExpressionStatementContextExt<'a>}

impl<'input> PlustParserContext<'input> for ExpressionStatementContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for ExpressionStatementContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_ExpressionStatement(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for ExpressionStatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_statement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_statement }
}

impl<'input> Borrow<StatementContextExt<'input>> for ExpressionStatementContext<'input>{
	fn borrow(&self) -> &StatementContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<StatementContextExt<'input>> for ExpressionStatementContext<'input>{
	fn borrow_mut(&mut self) -> &mut StatementContextExt<'input> { &mut self.base }
}

impl<'input> StatementContextAttrs<'input> for ExpressionStatementContext<'input> {}

impl<'input> ExpressionStatementContextExt<'input>{
	fn new(ctx: &dyn StatementContextAttrs<'input>) -> Rc<StatementContextAll<'input>>  {
		Rc::new(
			StatementContextAll::ExpressionStatementContext(
				BaseParserRuleContext::copy_from(ctx,ExpressionStatementContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type ReturnStatementContext<'input> = BaseParserRuleContext<'input,ReturnStatementContextExt<'input>>;

pub trait ReturnStatementContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token RETURN
	/// Returns `None` if there is no child corresponding to token RETURN
	fn RETURN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_RETURN, 0)
	}
	/// Retrieves first TerminalNode corresponding to token SEMICOLON
	/// Returns `None` if there is no child corresponding to token SEMICOLON
	fn SEMICOLON(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_SEMICOLON, 0)
	}
	fn expr(&self) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
}

impl<'input> ReturnStatementContextAttrs<'input> for ReturnStatementContext<'input>{}

pub struct ReturnStatementContextExt<'input>{
	base:StatementContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{ReturnStatementContextExt<'a>}

impl<'input> PlustParserContext<'input> for ReturnStatementContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for ReturnStatementContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_ReturnStatement(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for ReturnStatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_statement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_statement }
}

impl<'input> Borrow<StatementContextExt<'input>> for ReturnStatementContext<'input>{
	fn borrow(&self) -> &StatementContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<StatementContextExt<'input>> for ReturnStatementContext<'input>{
	fn borrow_mut(&mut self) -> &mut StatementContextExt<'input> { &mut self.base }
}

impl<'input> StatementContextAttrs<'input> for ReturnStatementContext<'input> {}

impl<'input> ReturnStatementContextExt<'input>{
	fn new(ctx: &dyn StatementContextAttrs<'input>) -> Rc<StatementContextAll<'input>>  {
		Rc::new(
			StatementContextAll::ReturnStatementContext(
				BaseParserRuleContext::copy_from(ctx,ReturnStatementContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type VarStatementContext<'input> = BaseParserRuleContext<'input,VarStatementContextExt<'input>>;

pub trait VarStatementContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token VAR
	/// Returns `None` if there is no child corresponding to token VAR
	fn VAR(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_VAR, 0)
	}
	/// Retrieves first TerminalNode corresponding to token IDENTIFIER
	/// Returns `None` if there is no child corresponding to token IDENTIFIER
	fn IDENTIFIER(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_IDENTIFIER, 0)
	}
	/// Retrieves first TerminalNode corresponding to token SEMICOLON
	/// Returns `None` if there is no child corresponding to token SEMICOLON
	fn SEMICOLON(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_SEMICOLON, 0)
	}
	/// Retrieves first TerminalNode corresponding to token EQUAL
	/// Returns `None` if there is no child corresponding to token EQUAL
	fn EQUAL(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_EQUAL, 0)
	}
	fn expr(&self) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
}

impl<'input> VarStatementContextAttrs<'input> for VarStatementContext<'input>{}

pub struct VarStatementContextExt<'input>{
	base:StatementContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{VarStatementContextExt<'a>}

impl<'input> PlustParserContext<'input> for VarStatementContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for VarStatementContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_VarStatement(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for VarStatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_statement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_statement }
}

impl<'input> Borrow<StatementContextExt<'input>> for VarStatementContext<'input>{
	fn borrow(&self) -> &StatementContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<StatementContextExt<'input>> for VarStatementContext<'input>{
	fn borrow_mut(&mut self) -> &mut StatementContextExt<'input> { &mut self.base }
}

impl<'input> StatementContextAttrs<'input> for VarStatementContext<'input> {}

impl<'input> VarStatementContextExt<'input>{
	fn new(ctx: &dyn StatementContextAttrs<'input>) -> Rc<StatementContextAll<'input>>  {
		Rc::new(
			StatementContextAll::VarStatementContext(
				BaseParserRuleContext::copy_from(ctx,VarStatementContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type BlockStatementContext<'input> = BaseParserRuleContext<'input,BlockStatementContextExt<'input>>;

pub trait BlockStatementContextAttrs<'input>: PlustParserContext<'input>{
	fn block(&self) -> Option<Rc<BlockContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
}

impl<'input> BlockStatementContextAttrs<'input> for BlockStatementContext<'input>{}

pub struct BlockStatementContextExt<'input>{
	base:StatementContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{BlockStatementContextExt<'a>}

impl<'input> PlustParserContext<'input> for BlockStatementContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for BlockStatementContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_BlockStatement(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for BlockStatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_statement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_statement }
}

impl<'input> Borrow<StatementContextExt<'input>> for BlockStatementContext<'input>{
	fn borrow(&self) -> &StatementContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<StatementContextExt<'input>> for BlockStatementContext<'input>{
	fn borrow_mut(&mut self) -> &mut StatementContextExt<'input> { &mut self.base }
}

impl<'input> StatementContextAttrs<'input> for BlockStatementContext<'input> {}

impl<'input> BlockStatementContextExt<'input>{
	fn new(ctx: &dyn StatementContextAttrs<'input>) -> Rc<StatementContextAll<'input>>  {
		Rc::new(
			StatementContextAll::BlockStatementContext(
				BaseParserRuleContext::copy_from(ctx,BlockStatementContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type WhileStatementContext<'input> = BaseParserRuleContext<'input,WhileStatementContextExt<'input>>;

pub trait WhileStatementContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token WHILE
	/// Returns `None` if there is no child corresponding to token WHILE
	fn WHILE(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_WHILE, 0)
	}
	/// Retrieves first TerminalNode corresponding to token LEFT_PAREN
	/// Returns `None` if there is no child corresponding to token LEFT_PAREN
	fn LEFT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_LEFT_PAREN, 0)
	}
	fn expr(&self) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
	/// Retrieves first TerminalNode corresponding to token RIGHT_PAREN
	/// Returns `None` if there is no child corresponding to token RIGHT_PAREN
	fn RIGHT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_RIGHT_PAREN, 0)
	}
	fn statement(&self) -> Option<Rc<StatementContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
}

impl<'input> WhileStatementContextAttrs<'input> for WhileStatementContext<'input>{}

pub struct WhileStatementContextExt<'input>{
	base:StatementContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{WhileStatementContextExt<'a>}

impl<'input> PlustParserContext<'input> for WhileStatementContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for WhileStatementContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_WhileStatement(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for WhileStatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_statement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_statement }
}

impl<'input> Borrow<StatementContextExt<'input>> for WhileStatementContext<'input>{
	fn borrow(&self) -> &StatementContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<StatementContextExt<'input>> for WhileStatementContext<'input>{
	fn borrow_mut(&mut self) -> &mut StatementContextExt<'input> { &mut self.base }
}

impl<'input> StatementContextAttrs<'input> for WhileStatementContext<'input> {}

impl<'input> WhileStatementContextExt<'input>{
	fn new(ctx: &dyn StatementContextAttrs<'input>) -> Rc<StatementContextAll<'input>>  {
		Rc::new(
			StatementContextAll::WhileStatementContext(
				BaseParserRuleContext::copy_from(ctx,WhileStatementContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type ForStatementContext<'input> = BaseParserRuleContext<'input,ForStatementContextExt<'input>>;

pub trait ForStatementContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token FOR
	/// Returns `None` if there is no child corresponding to token FOR
	fn FOR(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_FOR, 0)
	}
	/// Retrieves first TerminalNode corresponding to token LEFT_PAREN
	/// Returns `None` if there is no child corresponding to token LEFT_PAREN
	fn LEFT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_LEFT_PAREN, 0)
	}
	/// Retrieves first TerminalNode corresponding to token IDENTIFIER
	/// Returns `None` if there is no child corresponding to token IDENTIFIER
	fn IDENTIFIER(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_IDENTIFIER, 0)
	}
	/// Retrieves first TerminalNode corresponding to token IN
	/// Returns `None` if there is no child corresponding to token IN
	fn IN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_IN, 0)
	}
	fn expr(&self) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
	/// Retrieves first TerminalNode corresponding to token RIGHT_PAREN
	/// Returns `None` if there is no child corresponding to token RIGHT_PAREN
	fn RIGHT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_RIGHT_PAREN, 0)
	}
	fn statement(&self) -> Option<Rc<StatementContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
}

impl<'input> ForStatementContextAttrs<'input> for ForStatementContext<'input>{}

pub struct ForStatementContextExt<'input>{
	base:StatementContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{ForStatementContextExt<'a>}

impl<'input> PlustParserContext<'input> for ForStatementContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for ForStatementContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_ForStatement(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for ForStatementContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_statement }
	//fn type_rule_index() -> usize where Self: Sized { RULE_statement }
}

impl<'input> Borrow<StatementContextExt<'input>> for ForStatementContext<'input>{
	fn borrow(&self) -> &StatementContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<StatementContextExt<'input>> for ForStatementContext<'input>{
	fn borrow_mut(&mut self) -> &mut StatementContextExt<'input> { &mut self.base }
}

impl<'input> StatementContextAttrs<'input> for ForStatementContext<'input> {}

impl<'input> ForStatementContextExt<'input>{
	fn new(ctx: &dyn StatementContextAttrs<'input>) -> Rc<StatementContextAll<'input>>  {
		Rc::new(
			StatementContextAll::ForStatementContext(
				BaseParserRuleContext::copy_from(ctx,ForStatementContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn statement(&mut self,)
	-> Result<Rc<StatementContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = StatementContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 16, RULE_statement);
        let mut _localctx: Rc<StatementContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			recog.base.set_state(168);
			recog.err_handler.sync(&mut recog.base)?;
			match recog.base.input.la(1) {
			Plust_VAR 
				=> {
					let tmp = VarStatementContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 1)?;
					_localctx = tmp;
					{
					recog.base.set_state(129);
					recog.base.match_token(Plust_VAR,&mut recog.err_handler)?;

					recog.base.set_state(130);
					recog.base.match_token(Plust_IDENTIFIER,&mut recog.err_handler)?;

					recog.base.set_state(133);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if _la==Plust_EQUAL {
						{
						recog.base.set_state(131);
						recog.base.match_token(Plust_EQUAL,&mut recog.err_handler)?;

						/*InvokeRule expr*/
						recog.base.set_state(132);
						recog.expr_rec(0)?;

						}
					}

					recog.base.set_state(135);
					recog.base.match_token(Plust_SEMICOLON,&mut recog.err_handler)?;

					}
				}

			Plust_IF 
				=> {
					let tmp = IfStatementContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 2)?;
					_localctx = tmp;
					{
					recog.base.set_state(136);
					recog.base.match_token(Plust_IF,&mut recog.err_handler)?;

					recog.base.set_state(137);
					recog.base.match_token(Plust_LEFT_PAREN,&mut recog.err_handler)?;

					/*InvokeRule expr*/
					recog.base.set_state(138);
					recog.expr_rec(0)?;

					recog.base.set_state(139);
					recog.base.match_token(Plust_RIGHT_PAREN,&mut recog.err_handler)?;

					/*InvokeRule statement*/
					recog.base.set_state(140);
					recog.statement()?;

					recog.base.set_state(143);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(13,&mut recog.base)? {
						x if x == 1=>{
							{
							recog.base.set_state(141);
							recog.base.match_token(Plust_ELSE,&mut recog.err_handler)?;

							/*InvokeRule statement*/
							recog.base.set_state(142);
							recog.statement()?;

							}
						}

						_ => {}
					}
					}
				}

			Plust_WHILE 
				=> {
					let tmp = WhileStatementContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 3)?;
					_localctx = tmp;
					{
					recog.base.set_state(145);
					recog.base.match_token(Plust_WHILE,&mut recog.err_handler)?;

					recog.base.set_state(146);
					recog.base.match_token(Plust_LEFT_PAREN,&mut recog.err_handler)?;

					/*InvokeRule expr*/
					recog.base.set_state(147);
					recog.expr_rec(0)?;

					recog.base.set_state(148);
					recog.base.match_token(Plust_RIGHT_PAREN,&mut recog.err_handler)?;

					/*InvokeRule statement*/
					recog.base.set_state(149);
					recog.statement()?;

					}
				}

			Plust_FOR 
				=> {
					let tmp = ForStatementContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 4)?;
					_localctx = tmp;
					{
					recog.base.set_state(151);
					recog.base.match_token(Plust_FOR,&mut recog.err_handler)?;

					recog.base.set_state(152);
					recog.base.match_token(Plust_LEFT_PAREN,&mut recog.err_handler)?;

					recog.base.set_state(153);
					recog.base.match_token(Plust_IDENTIFIER,&mut recog.err_handler)?;

					recog.base.set_state(154);
					recog.base.match_token(Plust_IN,&mut recog.err_handler)?;

					/*InvokeRule expr*/
					recog.base.set_state(155);
					recog.expr_rec(0)?;

					recog.base.set_state(156);
					recog.base.match_token(Plust_RIGHT_PAREN,&mut recog.err_handler)?;

					/*InvokeRule statement*/
					recog.base.set_state(157);
					recog.statement()?;

					}
				}

			Plust_RETURN 
				=> {
					let tmp = ReturnStatementContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 5)?;
					_localctx = tmp;
					{
					recog.base.set_state(159);
					recog.base.match_token(Plust_RETURN,&mut recog.err_handler)?;

					recog.base.set_state(161);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if (((_la) & !0x3f) == 0 && ((1usize << _la) & 2359758) != 0) || ((((_la - 38)) & !0x3f) == 0 && ((1usize << (_la - 38)) & 36881) != 0) {
						{
						/*InvokeRule expr*/
						recog.base.set_state(160);
						recog.expr_rec(0)?;

						}
					}

					recog.base.set_state(163);
					recog.base.match_token(Plust_SEMICOLON,&mut recog.err_handler)?;

					}
				}

			Plust_LEFT_BRACE 
				=> {
					let tmp = BlockStatementContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 6)?;
					_localctx = tmp;
					{
					/*InvokeRule block*/
					recog.base.set_state(164);
					recog.block()?;

					}
				}

			Plust_FLOAT |Plust_INT |Plust_STRING |Plust_TRUE |Plust_FALSE |Plust_NULL |
			Plust_NOT |Plust_MATCH |Plust_LEFT_PAREN |Plust_LEFT_BRACKET |Plust_MINUS |
			Plust_IDENTIFIER 
				=> {
					let tmp = ExpressionStatementContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 7)?;
					_localctx = tmp;
					{
					/*InvokeRule expr*/
					recog.base.set_state(165);
					recog.expr_rec(0)?;

					recog.base.set_state(166);
					recog.base.match_token(Plust_SEMICOLON,&mut recog.err_handler)?;

					}
				}

				_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- expr ----------------
#[derive(Debug)]
pub enum ExprContextAll<'input>{
	LogicalOrExprContext(LogicalOrExprContext<'input>),
	PropertyGetExprContext(PropertyGetExprContext<'input>),
	MulDivExprContext(MulDivExprContext<'input>),
	EqualityExprContext(EqualityExprContext<'input>),
	ComparisonExprContext(ComparisonExprContext<'input>),
	PrimaryExprContext(PrimaryExprContext<'input>),
	CallExprContext(CallExprContext<'input>),
	NotExprContext(NotExprContext<'input>),
	AddSubExprContext(AddSubExprContext<'input>),
	LogicalAndExprContext(LogicalAndExprContext<'input>),
	NegateExprContext(NegateExprContext<'input>),
	AssignExprContext(AssignExprContext<'input>),
Error(ExprContext<'input>)
}
antlr4rust::tid!{ExprContextAll<'a>}

impl<'input> antlr4rust::parser_rule_context::DerefSeal for ExprContextAll<'input>{}

impl<'input> PlustParserContext<'input> for ExprContextAll<'input>{}

impl<'input> Deref for ExprContextAll<'input>{
	type Target = dyn ExprContextAttrs<'input> + 'input;
	fn deref(&self) -> &Self::Target{
		use ExprContextAll::*;
		match self{
			LogicalOrExprContext(inner) => inner,
			PropertyGetExprContext(inner) => inner,
			MulDivExprContext(inner) => inner,
			EqualityExprContext(inner) => inner,
			ComparisonExprContext(inner) => inner,
			PrimaryExprContext(inner) => inner,
			CallExprContext(inner) => inner,
			NotExprContext(inner) => inner,
			AddSubExprContext(inner) => inner,
			LogicalAndExprContext(inner) => inner,
			NegateExprContext(inner) => inner,
			AssignExprContext(inner) => inner,
Error(inner) => inner
		}
	}
}
impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for ExprContextAll<'input>{
    fn enter(&self, listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> { self.deref().enter(listener) }
    fn exit(&self, listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> { self.deref().exit(listener) }
}



pub type ExprContext<'input> = BaseParserRuleContext<'input,ExprContextExt<'input>>;

#[derive(Clone)]
pub struct ExprContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> PlustParserContext<'input> for ExprContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for ExprContext<'input>{
}

impl<'input> CustomRuleContext<'input> for ExprContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_expr }
	//fn type_rule_index() -> usize where Self: Sized { RULE_expr }
}
antlr4rust::tid!{ExprContextExt<'a>}

impl<'input> ExprContextExt<'input>{
	fn new(parent: Option<Rc<dyn PlustParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<ExprContextAll<'input>> {
		Rc::new(
		ExprContextAll::Error(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ExprContextExt{

				ph:PhantomData
			}),
		)
		)
	}
}

pub trait ExprContextAttrs<'input>: PlustParserContext<'input> + BorrowMut<ExprContextExt<'input>>{


}

impl<'input> ExprContextAttrs<'input> for ExprContext<'input>{}

pub type LogicalOrExprContext<'input> = BaseParserRuleContext<'input,LogicalOrExprContextExt<'input>>;

pub trait LogicalOrExprContextAttrs<'input>: PlustParserContext<'input>{
	fn expr_all(&self) ->  Vec<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.children_of_type()
	}
	fn expr(&self, i: usize) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(i)
	}
	/// Retrieves first TerminalNode corresponding to token OR
	/// Returns `None` if there is no child corresponding to token OR
	fn OR(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_OR, 0)
	}
}

impl<'input> LogicalOrExprContextAttrs<'input> for LogicalOrExprContext<'input>{}

pub struct LogicalOrExprContextExt<'input>{
	base:ExprContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{LogicalOrExprContextExt<'a>}

impl<'input> PlustParserContext<'input> for LogicalOrExprContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for LogicalOrExprContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_LogicalOrExpr(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for LogicalOrExprContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_expr }
	//fn type_rule_index() -> usize where Self: Sized { RULE_expr }
}

impl<'input> Borrow<ExprContextExt<'input>> for LogicalOrExprContext<'input>{
	fn borrow(&self) -> &ExprContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<ExprContextExt<'input>> for LogicalOrExprContext<'input>{
	fn borrow_mut(&mut self) -> &mut ExprContextExt<'input> { &mut self.base }
}

impl<'input> ExprContextAttrs<'input> for LogicalOrExprContext<'input> {}

impl<'input> LogicalOrExprContextExt<'input>{
	fn new(ctx: &dyn ExprContextAttrs<'input>) -> Rc<ExprContextAll<'input>>  {
		Rc::new(
			ExprContextAll::LogicalOrExprContext(
				BaseParserRuleContext::copy_from(ctx,LogicalOrExprContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type PropertyGetExprContext<'input> = BaseParserRuleContext<'input,PropertyGetExprContextExt<'input>>;

pub trait PropertyGetExprContextAttrs<'input>: PlustParserContext<'input>{
	fn expr(&self) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
	/// Retrieves first TerminalNode corresponding to token DOT
	/// Returns `None` if there is no child corresponding to token DOT
	fn DOT(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_DOT, 0)
	}
	/// Retrieves first TerminalNode corresponding to token IDENTIFIER
	/// Returns `None` if there is no child corresponding to token IDENTIFIER
	fn IDENTIFIER(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_IDENTIFIER, 0)
	}
}

impl<'input> PropertyGetExprContextAttrs<'input> for PropertyGetExprContext<'input>{}

pub struct PropertyGetExprContextExt<'input>{
	base:ExprContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{PropertyGetExprContextExt<'a>}

impl<'input> PlustParserContext<'input> for PropertyGetExprContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for PropertyGetExprContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_PropertyGetExpr(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for PropertyGetExprContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_expr }
	//fn type_rule_index() -> usize where Self: Sized { RULE_expr }
}

impl<'input> Borrow<ExprContextExt<'input>> for PropertyGetExprContext<'input>{
	fn borrow(&self) -> &ExprContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<ExprContextExt<'input>> for PropertyGetExprContext<'input>{
	fn borrow_mut(&mut self) -> &mut ExprContextExt<'input> { &mut self.base }
}

impl<'input> ExprContextAttrs<'input> for PropertyGetExprContext<'input> {}

impl<'input> PropertyGetExprContextExt<'input>{
	fn new(ctx: &dyn ExprContextAttrs<'input>) -> Rc<ExprContextAll<'input>>  {
		Rc::new(
			ExprContextAll::PropertyGetExprContext(
				BaseParserRuleContext::copy_from(ctx,PropertyGetExprContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type MulDivExprContext<'input> = BaseParserRuleContext<'input,MulDivExprContextExt<'input>>;

pub trait MulDivExprContextAttrs<'input>: PlustParserContext<'input>{
	fn expr_all(&self) ->  Vec<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.children_of_type()
	}
	fn expr(&self, i: usize) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(i)
	}
	/// Retrieves first TerminalNode corresponding to token STAR
	/// Returns `None` if there is no child corresponding to token STAR
	fn STAR(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_STAR, 0)
	}
	/// Retrieves first TerminalNode corresponding to token SLASH
	/// Returns `None` if there is no child corresponding to token SLASH
	fn SLASH(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_SLASH, 0)
	}
	/// Retrieves first TerminalNode corresponding to token PERCENT
	/// Returns `None` if there is no child corresponding to token PERCENT
	fn PERCENT(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_PERCENT, 0)
	}
}

impl<'input> MulDivExprContextAttrs<'input> for MulDivExprContext<'input>{}

pub struct MulDivExprContextExt<'input>{
	base:ExprContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{MulDivExprContextExt<'a>}

impl<'input> PlustParserContext<'input> for MulDivExprContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for MulDivExprContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_MulDivExpr(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for MulDivExprContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_expr }
	//fn type_rule_index() -> usize where Self: Sized { RULE_expr }
}

impl<'input> Borrow<ExprContextExt<'input>> for MulDivExprContext<'input>{
	fn borrow(&self) -> &ExprContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<ExprContextExt<'input>> for MulDivExprContext<'input>{
	fn borrow_mut(&mut self) -> &mut ExprContextExt<'input> { &mut self.base }
}

impl<'input> ExprContextAttrs<'input> for MulDivExprContext<'input> {}

impl<'input> MulDivExprContextExt<'input>{
	fn new(ctx: &dyn ExprContextAttrs<'input>) -> Rc<ExprContextAll<'input>>  {
		Rc::new(
			ExprContextAll::MulDivExprContext(
				BaseParserRuleContext::copy_from(ctx,MulDivExprContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type EqualityExprContext<'input> = BaseParserRuleContext<'input,EqualityExprContextExt<'input>>;

pub trait EqualityExprContextAttrs<'input>: PlustParserContext<'input>{
	fn expr_all(&self) ->  Vec<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.children_of_type()
	}
	fn expr(&self, i: usize) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(i)
	}
	/// Retrieves first TerminalNode corresponding to token EQUAL_EQUAL
	/// Returns `None` if there is no child corresponding to token EQUAL_EQUAL
	fn EQUAL_EQUAL(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_EQUAL_EQUAL, 0)
	}
	/// Retrieves first TerminalNode corresponding to token BANG_EQUAL
	/// Returns `None` if there is no child corresponding to token BANG_EQUAL
	fn BANG_EQUAL(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_BANG_EQUAL, 0)
	}
}

impl<'input> EqualityExprContextAttrs<'input> for EqualityExprContext<'input>{}

pub struct EqualityExprContextExt<'input>{
	base:ExprContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{EqualityExprContextExt<'a>}

impl<'input> PlustParserContext<'input> for EqualityExprContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for EqualityExprContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_EqualityExpr(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for EqualityExprContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_expr }
	//fn type_rule_index() -> usize where Self: Sized { RULE_expr }
}

impl<'input> Borrow<ExprContextExt<'input>> for EqualityExprContext<'input>{
	fn borrow(&self) -> &ExprContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<ExprContextExt<'input>> for EqualityExprContext<'input>{
	fn borrow_mut(&mut self) -> &mut ExprContextExt<'input> { &mut self.base }
}

impl<'input> ExprContextAttrs<'input> for EqualityExprContext<'input> {}

impl<'input> EqualityExprContextExt<'input>{
	fn new(ctx: &dyn ExprContextAttrs<'input>) -> Rc<ExprContextAll<'input>>  {
		Rc::new(
			ExprContextAll::EqualityExprContext(
				BaseParserRuleContext::copy_from(ctx,EqualityExprContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type ComparisonExprContext<'input> = BaseParserRuleContext<'input,ComparisonExprContextExt<'input>>;

pub trait ComparisonExprContextAttrs<'input>: PlustParserContext<'input>{
	fn expr_all(&self) ->  Vec<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.children_of_type()
	}
	fn expr(&self, i: usize) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(i)
	}
	/// Retrieves first TerminalNode corresponding to token LESS
	/// Returns `None` if there is no child corresponding to token LESS
	fn LESS(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_LESS, 0)
	}
	/// Retrieves first TerminalNode corresponding to token LESS_EQUAL
	/// Returns `None` if there is no child corresponding to token LESS_EQUAL
	fn LESS_EQUAL(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_LESS_EQUAL, 0)
	}
	/// Retrieves first TerminalNode corresponding to token GREATER
	/// Returns `None` if there is no child corresponding to token GREATER
	fn GREATER(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_GREATER, 0)
	}
	/// Retrieves first TerminalNode corresponding to token GREATER_EQUAL
	/// Returns `None` if there is no child corresponding to token GREATER_EQUAL
	fn GREATER_EQUAL(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_GREATER_EQUAL, 0)
	}
}

impl<'input> ComparisonExprContextAttrs<'input> for ComparisonExprContext<'input>{}

pub struct ComparisonExprContextExt<'input>{
	base:ExprContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{ComparisonExprContextExt<'a>}

impl<'input> PlustParserContext<'input> for ComparisonExprContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for ComparisonExprContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_ComparisonExpr(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for ComparisonExprContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_expr }
	//fn type_rule_index() -> usize where Self: Sized { RULE_expr }
}

impl<'input> Borrow<ExprContextExt<'input>> for ComparisonExprContext<'input>{
	fn borrow(&self) -> &ExprContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<ExprContextExt<'input>> for ComparisonExprContext<'input>{
	fn borrow_mut(&mut self) -> &mut ExprContextExt<'input> { &mut self.base }
}

impl<'input> ExprContextAttrs<'input> for ComparisonExprContext<'input> {}

impl<'input> ComparisonExprContextExt<'input>{
	fn new(ctx: &dyn ExprContextAttrs<'input>) -> Rc<ExprContextAll<'input>>  {
		Rc::new(
			ExprContextAll::ComparisonExprContext(
				BaseParserRuleContext::copy_from(ctx,ComparisonExprContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type PrimaryExprContext<'input> = BaseParserRuleContext<'input,PrimaryExprContextExt<'input>>;

pub trait PrimaryExprContextAttrs<'input>: PlustParserContext<'input>{
	fn primary(&self) -> Option<Rc<PrimaryContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
}

impl<'input> PrimaryExprContextAttrs<'input> for PrimaryExprContext<'input>{}

pub struct PrimaryExprContextExt<'input>{
	base:ExprContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{PrimaryExprContextExt<'a>}

impl<'input> PlustParserContext<'input> for PrimaryExprContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for PrimaryExprContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_PrimaryExpr(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for PrimaryExprContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_expr }
	//fn type_rule_index() -> usize where Self: Sized { RULE_expr }
}

impl<'input> Borrow<ExprContextExt<'input>> for PrimaryExprContext<'input>{
	fn borrow(&self) -> &ExprContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<ExprContextExt<'input>> for PrimaryExprContext<'input>{
	fn borrow_mut(&mut self) -> &mut ExprContextExt<'input> { &mut self.base }
}

impl<'input> ExprContextAttrs<'input> for PrimaryExprContext<'input> {}

impl<'input> PrimaryExprContextExt<'input>{
	fn new(ctx: &dyn ExprContextAttrs<'input>) -> Rc<ExprContextAll<'input>>  {
		Rc::new(
			ExprContextAll::PrimaryExprContext(
				BaseParserRuleContext::copy_from(ctx,PrimaryExprContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type CallExprContext<'input> = BaseParserRuleContext<'input,CallExprContextExt<'input>>;

pub trait CallExprContextAttrs<'input>: PlustParserContext<'input>{
	fn expr(&self) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
	/// Retrieves first TerminalNode corresponding to token LEFT_PAREN
	/// Returns `None` if there is no child corresponding to token LEFT_PAREN
	fn LEFT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_LEFT_PAREN, 0)
	}
	/// Retrieves first TerminalNode corresponding to token RIGHT_PAREN
	/// Returns `None` if there is no child corresponding to token RIGHT_PAREN
	fn RIGHT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_RIGHT_PAREN, 0)
	}
	fn arguments(&self) -> Option<Rc<ArgumentsContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
}

impl<'input> CallExprContextAttrs<'input> for CallExprContext<'input>{}

pub struct CallExprContextExt<'input>{
	base:ExprContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{CallExprContextExt<'a>}

impl<'input> PlustParserContext<'input> for CallExprContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for CallExprContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_CallExpr(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for CallExprContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_expr }
	//fn type_rule_index() -> usize where Self: Sized { RULE_expr }
}

impl<'input> Borrow<ExprContextExt<'input>> for CallExprContext<'input>{
	fn borrow(&self) -> &ExprContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<ExprContextExt<'input>> for CallExprContext<'input>{
	fn borrow_mut(&mut self) -> &mut ExprContextExt<'input> { &mut self.base }
}

impl<'input> ExprContextAttrs<'input> for CallExprContext<'input> {}

impl<'input> CallExprContextExt<'input>{
	fn new(ctx: &dyn ExprContextAttrs<'input>) -> Rc<ExprContextAll<'input>>  {
		Rc::new(
			ExprContextAll::CallExprContext(
				BaseParserRuleContext::copy_from(ctx,CallExprContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type NotExprContext<'input> = BaseParserRuleContext<'input,NotExprContextExt<'input>>;

pub trait NotExprContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token NOT
	/// Returns `None` if there is no child corresponding to token NOT
	fn NOT(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_NOT, 0)
	}
	fn expr(&self) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
}

impl<'input> NotExprContextAttrs<'input> for NotExprContext<'input>{}

pub struct NotExprContextExt<'input>{
	base:ExprContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{NotExprContextExt<'a>}

impl<'input> PlustParserContext<'input> for NotExprContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for NotExprContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_NotExpr(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for NotExprContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_expr }
	//fn type_rule_index() -> usize where Self: Sized { RULE_expr }
}

impl<'input> Borrow<ExprContextExt<'input>> for NotExprContext<'input>{
	fn borrow(&self) -> &ExprContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<ExprContextExt<'input>> for NotExprContext<'input>{
	fn borrow_mut(&mut self) -> &mut ExprContextExt<'input> { &mut self.base }
}

impl<'input> ExprContextAttrs<'input> for NotExprContext<'input> {}

impl<'input> NotExprContextExt<'input>{
	fn new(ctx: &dyn ExprContextAttrs<'input>) -> Rc<ExprContextAll<'input>>  {
		Rc::new(
			ExprContextAll::NotExprContext(
				BaseParserRuleContext::copy_from(ctx,NotExprContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type AddSubExprContext<'input> = BaseParserRuleContext<'input,AddSubExprContextExt<'input>>;

pub trait AddSubExprContextAttrs<'input>: PlustParserContext<'input>{
	fn expr_all(&self) ->  Vec<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.children_of_type()
	}
	fn expr(&self, i: usize) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(i)
	}
	/// Retrieves first TerminalNode corresponding to token PLUS
	/// Returns `None` if there is no child corresponding to token PLUS
	fn PLUS(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_PLUS, 0)
	}
	/// Retrieves first TerminalNode corresponding to token MINUS
	/// Returns `None` if there is no child corresponding to token MINUS
	fn MINUS(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_MINUS, 0)
	}
}

impl<'input> AddSubExprContextAttrs<'input> for AddSubExprContext<'input>{}

pub struct AddSubExprContextExt<'input>{
	base:ExprContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{AddSubExprContextExt<'a>}

impl<'input> PlustParserContext<'input> for AddSubExprContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for AddSubExprContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_AddSubExpr(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for AddSubExprContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_expr }
	//fn type_rule_index() -> usize where Self: Sized { RULE_expr }
}

impl<'input> Borrow<ExprContextExt<'input>> for AddSubExprContext<'input>{
	fn borrow(&self) -> &ExprContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<ExprContextExt<'input>> for AddSubExprContext<'input>{
	fn borrow_mut(&mut self) -> &mut ExprContextExt<'input> { &mut self.base }
}

impl<'input> ExprContextAttrs<'input> for AddSubExprContext<'input> {}

impl<'input> AddSubExprContextExt<'input>{
	fn new(ctx: &dyn ExprContextAttrs<'input>) -> Rc<ExprContextAll<'input>>  {
		Rc::new(
			ExprContextAll::AddSubExprContext(
				BaseParserRuleContext::copy_from(ctx,AddSubExprContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type LogicalAndExprContext<'input> = BaseParserRuleContext<'input,LogicalAndExprContextExt<'input>>;

pub trait LogicalAndExprContextAttrs<'input>: PlustParserContext<'input>{
	fn expr_all(&self) ->  Vec<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.children_of_type()
	}
	fn expr(&self, i: usize) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(i)
	}
	/// Retrieves first TerminalNode corresponding to token AND
	/// Returns `None` if there is no child corresponding to token AND
	fn AND(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_AND, 0)
	}
}

impl<'input> LogicalAndExprContextAttrs<'input> for LogicalAndExprContext<'input>{}

pub struct LogicalAndExprContextExt<'input>{
	base:ExprContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{LogicalAndExprContextExt<'a>}

impl<'input> PlustParserContext<'input> for LogicalAndExprContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for LogicalAndExprContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_LogicalAndExpr(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for LogicalAndExprContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_expr }
	//fn type_rule_index() -> usize where Self: Sized { RULE_expr }
}

impl<'input> Borrow<ExprContextExt<'input>> for LogicalAndExprContext<'input>{
	fn borrow(&self) -> &ExprContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<ExprContextExt<'input>> for LogicalAndExprContext<'input>{
	fn borrow_mut(&mut self) -> &mut ExprContextExt<'input> { &mut self.base }
}

impl<'input> ExprContextAttrs<'input> for LogicalAndExprContext<'input> {}

impl<'input> LogicalAndExprContextExt<'input>{
	fn new(ctx: &dyn ExprContextAttrs<'input>) -> Rc<ExprContextAll<'input>>  {
		Rc::new(
			ExprContextAll::LogicalAndExprContext(
				BaseParserRuleContext::copy_from(ctx,LogicalAndExprContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type NegateExprContext<'input> = BaseParserRuleContext<'input,NegateExprContextExt<'input>>;

pub trait NegateExprContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token MINUS
	/// Returns `None` if there is no child corresponding to token MINUS
	fn MINUS(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_MINUS, 0)
	}
	fn expr(&self) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
}

impl<'input> NegateExprContextAttrs<'input> for NegateExprContext<'input>{}

pub struct NegateExprContextExt<'input>{
	base:ExprContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{NegateExprContextExt<'a>}

impl<'input> PlustParserContext<'input> for NegateExprContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for NegateExprContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_NegateExpr(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for NegateExprContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_expr }
	//fn type_rule_index() -> usize where Self: Sized { RULE_expr }
}

impl<'input> Borrow<ExprContextExt<'input>> for NegateExprContext<'input>{
	fn borrow(&self) -> &ExprContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<ExprContextExt<'input>> for NegateExprContext<'input>{
	fn borrow_mut(&mut self) -> &mut ExprContextExt<'input> { &mut self.base }
}

impl<'input> ExprContextAttrs<'input> for NegateExprContext<'input> {}

impl<'input> NegateExprContextExt<'input>{
	fn new(ctx: &dyn ExprContextAttrs<'input>) -> Rc<ExprContextAll<'input>>  {
		Rc::new(
			ExprContextAll::NegateExprContext(
				BaseParserRuleContext::copy_from(ctx,NegateExprContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type AssignExprContext<'input> = BaseParserRuleContext<'input,AssignExprContextExt<'input>>;

pub trait AssignExprContextAttrs<'input>: PlustParserContext<'input>{
	fn expr_all(&self) ->  Vec<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.children_of_type()
	}
	fn expr(&self, i: usize) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(i)
	}
	/// Retrieves first TerminalNode corresponding to token EQUAL
	/// Returns `None` if there is no child corresponding to token EQUAL
	fn EQUAL(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_EQUAL, 0)
	}
}

impl<'input> AssignExprContextAttrs<'input> for AssignExprContext<'input>{}

pub struct AssignExprContextExt<'input>{
	base:ExprContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{AssignExprContextExt<'a>}

impl<'input> PlustParserContext<'input> for AssignExprContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for AssignExprContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_AssignExpr(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for AssignExprContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_expr }
	//fn type_rule_index() -> usize where Self: Sized { RULE_expr }
}

impl<'input> Borrow<ExprContextExt<'input>> for AssignExprContext<'input>{
	fn borrow(&self) -> &ExprContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<ExprContextExt<'input>> for AssignExprContext<'input>{
	fn borrow_mut(&mut self) -> &mut ExprContextExt<'input> { &mut self.base }
}

impl<'input> ExprContextAttrs<'input> for AssignExprContext<'input> {}

impl<'input> AssignExprContextExt<'input>{
	fn new(ctx: &dyn ExprContextAttrs<'input>) -> Rc<ExprContextAll<'input>>  {
		Rc::new(
			ExprContextAll::AssignExprContext(
				BaseParserRuleContext::copy_from(ctx,AssignExprContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn  expr(&mut self,)
	-> Result<Rc<ExprContextAll<'input>>,ANTLRError> {
		self.expr_rec(0)
	}

	fn expr_rec(&mut self, _p: i32)
	-> Result<Rc<ExprContextAll<'input>>,ANTLRError> {
		let recog = self;
		let _parentctx = recog.ctx.take();
		let _parentState = recog.base.get_state();
		let mut _localctx = ExprContextExt::new(_parentctx.clone(), recog.base.get_state());
		recog.base.enter_recursion_rule(_localctx.clone(), 18, RULE_expr, _p);
	    let mut _localctx: Rc<ExprContextAll> = _localctx;
        let mut _prevctx = _localctx.clone();
		let _startState = 18;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {
			let mut _alt: i32;
			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(176);
			recog.err_handler.sync(&mut recog.base)?;
			match recog.base.input.la(1) {
			Plust_MINUS 
				=> {
					{
					let mut tmp = NegateExprContextExt::new(&**_localctx);
					recog.ctx = Some(tmp.clone());
					_localctx = tmp;
					_prevctx = _localctx.clone();

					recog.base.set_state(171);
					recog.base.match_token(Plust_MINUS,&mut recog.err_handler)?;

					/*InvokeRule expr*/
					recog.base.set_state(172);
					recog.expr_rec(10)?;

					}
				}

			Plust_NOT 
				=> {
					{
					let mut tmp = NotExprContextExt::new(&**_localctx);
					recog.ctx = Some(tmp.clone());
					_localctx = tmp;
					_prevctx = _localctx.clone();
					recog.base.set_state(173);
					recog.base.match_token(Plust_NOT,&mut recog.err_handler)?;

					/*InvokeRule expr*/
					recog.base.set_state(174);
					recog.expr_rec(9)?;

					}
				}

			Plust_FLOAT |Plust_INT |Plust_STRING |Plust_TRUE |Plust_FALSE |Plust_NULL |
			Plust_MATCH |Plust_LEFT_PAREN |Plust_LEFT_BRACKET |Plust_IDENTIFIER 
				=> {
					{
					let mut tmp = PrimaryExprContextExt::new(&**_localctx);
					recog.ctx = Some(tmp.clone());
					_localctx = tmp;
					_prevctx = _localctx.clone();
					/*InvokeRule primary*/
					recog.base.set_state(175);
					recog.primary()?;

					}
				}

				_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
			}
			let tmp = recog.input.lt(-1).cloned();
			recog.ctx.as_ref().unwrap().set_stop(tmp);
			recog.base.set_state(210);
			recog.err_handler.sync(&mut recog.base)?;
			_alt = recog.interpreter.adaptive_predict(19,&mut recog.base)?;
			while { _alt!=2 && _alt!=INVALID_ALT } {
				if _alt==1 {
					recog.trigger_exit_rule_event()?;
					_prevctx = _localctx.clone();
					{
					recog.base.set_state(208);
					recog.err_handler.sync(&mut recog.base)?;
					match  recog.interpreter.adaptive_predict(18,&mut recog.base)? {
						1 =>{
							{
							/*recRuleLabeledAltStartAction*/
							let mut tmp = MulDivExprContextExt::new(&**ExprContextExt::new(_parentctx.clone(), _parentState));
							recog.push_new_recursion_context(tmp.clone(), _startState, RULE_expr)?;
							_localctx = tmp;
							recog.base.set_state(178);
							if !({let _localctx = Some(_localctx.clone());
							recog.precpred(None, 8)}) {
								Err(FailedPredicateError::new(&mut recog.base, Some("recog.precpred(None, 8)".to_owned()), None))?;
							}
							recog.base.set_state(179);
							_la = recog.base.input.la(1);
							if { !(((((_la - 47)) & !0x3f) == 0 && ((1usize << (_la - 47)) & 49) != 0)) } {
								recog.err_handler.recover_inline(&mut recog.base)?;

							}
							else {
								if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
								recog.err_handler.report_match(&mut recog.base);
								recog.base.consume(&mut recog.err_handler);
							}
							/*InvokeRule expr*/
							recog.base.set_state(180);
							recog.expr_rec(9)?;

							}
						}
					,
						2 =>{
							{
							/*recRuleLabeledAltStartAction*/
							let mut tmp = AddSubExprContextExt::new(&**ExprContextExt::new(_parentctx.clone(), _parentState));
							recog.push_new_recursion_context(tmp.clone(), _startState, RULE_expr)?;
							_localctx = tmp;
							recog.base.set_state(181);
							if !({let _localctx = Some(_localctx.clone());
							recog.precpred(None, 7)}) {
								Err(FailedPredicateError::new(&mut recog.base, Some("recog.precpred(None, 7)".to_owned()), None))?;
							}
							recog.base.set_state(182);
							_la = recog.base.input.la(1);
							if { !(_la==Plust_PLUS || _la==Plust_MINUS) } {
								recog.err_handler.recover_inline(&mut recog.base)?;

							}
							else {
								if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
								recog.err_handler.report_match(&mut recog.base);
								recog.base.consume(&mut recog.err_handler);
							}
							/*InvokeRule expr*/
							recog.base.set_state(183);
							recog.expr_rec(8)?;

							}
						}
					,
						3 =>{
							{
							/*recRuleLabeledAltStartAction*/
							let mut tmp = ComparisonExprContextExt::new(&**ExprContextExt::new(_parentctx.clone(), _parentState));
							recog.push_new_recursion_context(tmp.clone(), _startState, RULE_expr)?;
							_localctx = tmp;
							recog.base.set_state(184);
							if !({let _localctx = Some(_localctx.clone());
							recog.precpred(None, 6)}) {
								Err(FailedPredicateError::new(&mut recog.base, Some("recog.precpred(None, 6)".to_owned()), None))?;
							}
							recog.base.set_state(185);
							_la = recog.base.input.la(1);
							if { !(((((_la - 33)) & !0x3f) == 0 && ((1usize << (_la - 33)) & 27) != 0)) } {
								recog.err_handler.recover_inline(&mut recog.base)?;

							}
							else {
								if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
								recog.err_handler.report_match(&mut recog.base);
								recog.base.consume(&mut recog.err_handler);
							}
							/*InvokeRule expr*/
							recog.base.set_state(186);
							recog.expr_rec(7)?;

							}
						}
					,
						4 =>{
							{
							/*recRuleLabeledAltStartAction*/
							let mut tmp = EqualityExprContextExt::new(&**ExprContextExt::new(_parentctx.clone(), _parentState));
							recog.push_new_recursion_context(tmp.clone(), _startState, RULE_expr)?;
							_localctx = tmp;
							recog.base.set_state(187);
							if !({let _localctx = Some(_localctx.clone());
							recog.precpred(None, 5)}) {
								Err(FailedPredicateError::new(&mut recog.base, Some("recog.precpred(None, 5)".to_owned()), None))?;
							}
							recog.base.set_state(188);
							_la = recog.base.input.la(1);
							if { !(_la==Plust_EQUAL_EQUAL || _la==Plust_BANG_EQUAL) } {
								recog.err_handler.recover_inline(&mut recog.base)?;

							}
							else {
								if  recog.base.input.la(1)==TOKEN_EOF { recog.base.matched_eof = true };
								recog.err_handler.report_match(&mut recog.base);
								recog.base.consume(&mut recog.err_handler);
							}
							/*InvokeRule expr*/
							recog.base.set_state(189);
							recog.expr_rec(6)?;

							}
						}
					,
						5 =>{
							{
							/*recRuleLabeledAltStartAction*/
							let mut tmp = LogicalAndExprContextExt::new(&**ExprContextExt::new(_parentctx.clone(), _parentState));
							recog.push_new_recursion_context(tmp.clone(), _startState, RULE_expr)?;
							_localctx = tmp;
							recog.base.set_state(190);
							if !({let _localctx = Some(_localctx.clone());
							recog.precpred(None, 4)}) {
								Err(FailedPredicateError::new(&mut recog.base, Some("recog.precpred(None, 4)".to_owned()), None))?;
							}
							recog.base.set_state(191);
							recog.base.match_token(Plust_AND,&mut recog.err_handler)?;

							/*InvokeRule expr*/
							recog.base.set_state(192);
							recog.expr_rec(5)?;

							}
						}
					,
						6 =>{
							{
							/*recRuleLabeledAltStartAction*/
							let mut tmp = LogicalOrExprContextExt::new(&**ExprContextExt::new(_parentctx.clone(), _parentState));
							recog.push_new_recursion_context(tmp.clone(), _startState, RULE_expr)?;
							_localctx = tmp;
							recog.base.set_state(193);
							if !({let _localctx = Some(_localctx.clone());
							recog.precpred(None, 3)}) {
								Err(FailedPredicateError::new(&mut recog.base, Some("recog.precpred(None, 3)".to_owned()), None))?;
							}
							recog.base.set_state(194);
							recog.base.match_token(Plust_OR,&mut recog.err_handler)?;

							/*InvokeRule expr*/
							recog.base.set_state(195);
							recog.expr_rec(4)?;

							}
						}
					,
						7 =>{
							{
							/*recRuleLabeledAltStartAction*/
							let mut tmp = AssignExprContextExt::new(&**ExprContextExt::new(_parentctx.clone(), _parentState));
							recog.push_new_recursion_context(tmp.clone(), _startState, RULE_expr)?;
							_localctx = tmp;
							recog.base.set_state(196);
							if !({let _localctx = Some(_localctx.clone());
							recog.precpred(None, 2)}) {
								Err(FailedPredicateError::new(&mut recog.base, Some("recog.precpred(None, 2)".to_owned()), None))?;
							}
							recog.base.set_state(197);
							recog.base.match_token(Plust_EQUAL,&mut recog.err_handler)?;

							/*InvokeRule expr*/
							recog.base.set_state(198);
							recog.expr_rec(2)?;

							}
						}
					,
						8 =>{
							{
							/*recRuleLabeledAltStartAction*/
							let mut tmp = CallExprContextExt::new(&**ExprContextExt::new(_parentctx.clone(), _parentState));
							recog.push_new_recursion_context(tmp.clone(), _startState, RULE_expr)?;
							_localctx = tmp;
							recog.base.set_state(199);
							if !({let _localctx = Some(_localctx.clone());
							recog.precpred(None, 12)}) {
								Err(FailedPredicateError::new(&mut recog.base, Some("recog.precpred(None, 12)".to_owned()), None))?;
							}
							recog.base.set_state(200);
							recog.base.match_token(Plust_LEFT_PAREN,&mut recog.err_handler)?;

							recog.base.set_state(202);
							recog.err_handler.sync(&mut recog.base)?;
							_la = recog.base.input.la(1);
							if (((_la) & !0x3f) == 0 && ((1usize << _la) & 2359758) != 0) || ((((_la - 38)) & !0x3f) == 0 && ((1usize << (_la - 38)) & 36881) != 0) {
								{
								/*InvokeRule arguments*/
								recog.base.set_state(201);
								recog.arguments()?;

								}
							}

							recog.base.set_state(204);
							recog.base.match_token(Plust_RIGHT_PAREN,&mut recog.err_handler)?;

							}
						}
					,
						9 =>{
							{
							/*recRuleLabeledAltStartAction*/
							let mut tmp = PropertyGetExprContextExt::new(&**ExprContextExt::new(_parentctx.clone(), _parentState));
							recog.push_new_recursion_context(tmp.clone(), _startState, RULE_expr)?;
							_localctx = tmp;
							recog.base.set_state(205);
							if !({let _localctx = Some(_localctx.clone());
							recog.precpred(None, 11)}) {
								Err(FailedPredicateError::new(&mut recog.base, Some("recog.precpred(None, 11)".to_owned()), None))?;
							}
							recog.base.set_state(206);
							recog.base.match_token(Plust_DOT,&mut recog.err_handler)?;

							recog.base.set_state(207);
							recog.base.match_token(Plust_IDENTIFIER,&mut recog.err_handler)?;

							}
						}

						_ => {}
					}
					} 
				}
				recog.base.set_state(212);
				recog.err_handler.sync(&mut recog.base)?;
				_alt = recog.interpreter.adaptive_predict(19,&mut recog.base)?;
			}
			}
			Ok(())
		})();
		match result {
		Ok(_) => {},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re)=>{
			//_localctx.exception = re;
			recog.err_handler.report_error(&mut recog.base, re);
	        recog.err_handler.recover(&mut recog.base, re)?;}
		}
		recog.base.unroll_recursion_context(_parentctx)?;

		Ok(_localctx)
	}
}
//------------------- arguments ----------------
pub type ArgumentsContextAll<'input> = ArgumentsContext<'input>;


pub type ArgumentsContext<'input> = BaseParserRuleContext<'input,ArgumentsContextExt<'input>>;

#[derive(Clone)]
pub struct ArgumentsContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> PlustParserContext<'input> for ArgumentsContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for ArgumentsContext<'input>{
		fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_arguments(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_arguments(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for ArgumentsContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_arguments }
	//fn type_rule_index() -> usize where Self: Sized { RULE_arguments }
}
antlr4rust::tid!{ArgumentsContextExt<'a>}

impl<'input> ArgumentsContextExt<'input>{
	fn new(parent: Option<Rc<dyn PlustParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<ArgumentsContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,ArgumentsContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait ArgumentsContextAttrs<'input>: PlustParserContext<'input> + BorrowMut<ArgumentsContextExt<'input>>{

fn expr_all(&self) ->  Vec<Rc<ExprContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn expr(&self, i: usize) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves all `TerminalNode`s corresponding to token COMMA in current rule
fn COMMA_all(&self) -> Vec<Rc<TerminalNode<'input,PlustParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token COMMA, starting from 0.
/// Returns `None` if number of children corresponding to token COMMA is less or equal than `i`.
fn COMMA(&self, i: usize) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_COMMA, i)
}

}

impl<'input> ArgumentsContextAttrs<'input> for ArgumentsContext<'input>{}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn arguments(&mut self,)
	-> Result<Rc<ArgumentsContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = ArgumentsContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 20, RULE_arguments);
        let mut _localctx: Rc<ArgumentsContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			/*InvokeRule expr*/
			recog.base.set_state(213);
			recog.expr_rec(0)?;

			recog.base.set_state(218);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while _la==Plust_COMMA {
				{
				{
				recog.base.set_state(214);
				recog.base.match_token(Plust_COMMA,&mut recog.err_handler)?;

				/*InvokeRule expr*/
				recog.base.set_state(215);
				recog.expr_rec(0)?;

				}
				}
				recog.base.set_state(220);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- primary ----------------
#[derive(Debug)]
pub enum PrimaryContextAll<'input>{
	VariablePrimaryContext(VariablePrimaryContext<'input>),
	StringLiteralContext(StringLiteralContext<'input>),
	TrueLiteralContext(TrueLiteralContext<'input>),
	FloatLiteralContext(FloatLiteralContext<'input>),
	MatchPrimaryContext(MatchPrimaryContext<'input>),
	IntLiteralContext(IntLiteralContext<'input>),
	ParenthesizedExprContext(ParenthesizedExprContext<'input>),
	NullLiteralContext(NullLiteralContext<'input>),
	ArrayLiteralContext(ArrayLiteralContext<'input>),
	FalseLiteralContext(FalseLiteralContext<'input>),
Error(PrimaryContext<'input>)
}
antlr4rust::tid!{PrimaryContextAll<'a>}

impl<'input> antlr4rust::parser_rule_context::DerefSeal for PrimaryContextAll<'input>{}

impl<'input> PlustParserContext<'input> for PrimaryContextAll<'input>{}

impl<'input> Deref for PrimaryContextAll<'input>{
	type Target = dyn PrimaryContextAttrs<'input> + 'input;
	fn deref(&self) -> &Self::Target{
		use PrimaryContextAll::*;
		match self{
			VariablePrimaryContext(inner) => inner,
			StringLiteralContext(inner) => inner,
			TrueLiteralContext(inner) => inner,
			FloatLiteralContext(inner) => inner,
			MatchPrimaryContext(inner) => inner,
			IntLiteralContext(inner) => inner,
			ParenthesizedExprContext(inner) => inner,
			NullLiteralContext(inner) => inner,
			ArrayLiteralContext(inner) => inner,
			FalseLiteralContext(inner) => inner,
Error(inner) => inner
		}
	}
}
impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for PrimaryContextAll<'input>{
    fn enter(&self, listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> { self.deref().enter(listener) }
    fn exit(&self, listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> { self.deref().exit(listener) }
}



pub type PrimaryContext<'input> = BaseParserRuleContext<'input,PrimaryContextExt<'input>>;

#[derive(Clone)]
pub struct PrimaryContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> PlustParserContext<'input> for PrimaryContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for PrimaryContext<'input>{
}

impl<'input> CustomRuleContext<'input> for PrimaryContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_primary }
	//fn type_rule_index() -> usize where Self: Sized { RULE_primary }
}
antlr4rust::tid!{PrimaryContextExt<'a>}

impl<'input> PrimaryContextExt<'input>{
	fn new(parent: Option<Rc<dyn PlustParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<PrimaryContextAll<'input>> {
		Rc::new(
		PrimaryContextAll::Error(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,PrimaryContextExt{

				ph:PhantomData
			}),
		)
		)
	}
}

pub trait PrimaryContextAttrs<'input>: PlustParserContext<'input> + BorrowMut<PrimaryContextExt<'input>>{


}

impl<'input> PrimaryContextAttrs<'input> for PrimaryContext<'input>{}

pub type VariablePrimaryContext<'input> = BaseParserRuleContext<'input,VariablePrimaryContextExt<'input>>;

pub trait VariablePrimaryContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token IDENTIFIER
	/// Returns `None` if there is no child corresponding to token IDENTIFIER
	fn IDENTIFIER(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_IDENTIFIER, 0)
	}
}

impl<'input> VariablePrimaryContextAttrs<'input> for VariablePrimaryContext<'input>{}

pub struct VariablePrimaryContextExt<'input>{
	base:PrimaryContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{VariablePrimaryContextExt<'a>}

impl<'input> PlustParserContext<'input> for VariablePrimaryContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for VariablePrimaryContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_VariablePrimary(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for VariablePrimaryContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_primary }
	//fn type_rule_index() -> usize where Self: Sized { RULE_primary }
}

impl<'input> Borrow<PrimaryContextExt<'input>> for VariablePrimaryContext<'input>{
	fn borrow(&self) -> &PrimaryContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<PrimaryContextExt<'input>> for VariablePrimaryContext<'input>{
	fn borrow_mut(&mut self) -> &mut PrimaryContextExt<'input> { &mut self.base }
}

impl<'input> PrimaryContextAttrs<'input> for VariablePrimaryContext<'input> {}

impl<'input> VariablePrimaryContextExt<'input>{
	fn new(ctx: &dyn PrimaryContextAttrs<'input>) -> Rc<PrimaryContextAll<'input>>  {
		Rc::new(
			PrimaryContextAll::VariablePrimaryContext(
				BaseParserRuleContext::copy_from(ctx,VariablePrimaryContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type StringLiteralContext<'input> = BaseParserRuleContext<'input,StringLiteralContextExt<'input>>;

pub trait StringLiteralContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token STRING
	/// Returns `None` if there is no child corresponding to token STRING
	fn STRING(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_STRING, 0)
	}
}

impl<'input> StringLiteralContextAttrs<'input> for StringLiteralContext<'input>{}

pub struct StringLiteralContextExt<'input>{
	base:PrimaryContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{StringLiteralContextExt<'a>}

impl<'input> PlustParserContext<'input> for StringLiteralContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for StringLiteralContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_StringLiteral(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for StringLiteralContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_primary }
	//fn type_rule_index() -> usize where Self: Sized { RULE_primary }
}

impl<'input> Borrow<PrimaryContextExt<'input>> for StringLiteralContext<'input>{
	fn borrow(&self) -> &PrimaryContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<PrimaryContextExt<'input>> for StringLiteralContext<'input>{
	fn borrow_mut(&mut self) -> &mut PrimaryContextExt<'input> { &mut self.base }
}

impl<'input> PrimaryContextAttrs<'input> for StringLiteralContext<'input> {}

impl<'input> StringLiteralContextExt<'input>{
	fn new(ctx: &dyn PrimaryContextAttrs<'input>) -> Rc<PrimaryContextAll<'input>>  {
		Rc::new(
			PrimaryContextAll::StringLiteralContext(
				BaseParserRuleContext::copy_from(ctx,StringLiteralContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type TrueLiteralContext<'input> = BaseParserRuleContext<'input,TrueLiteralContextExt<'input>>;

pub trait TrueLiteralContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token TRUE
	/// Returns `None` if there is no child corresponding to token TRUE
	fn TRUE(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_TRUE, 0)
	}
}

impl<'input> TrueLiteralContextAttrs<'input> for TrueLiteralContext<'input>{}

pub struct TrueLiteralContextExt<'input>{
	base:PrimaryContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{TrueLiteralContextExt<'a>}

impl<'input> PlustParserContext<'input> for TrueLiteralContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for TrueLiteralContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_TrueLiteral(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for TrueLiteralContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_primary }
	//fn type_rule_index() -> usize where Self: Sized { RULE_primary }
}

impl<'input> Borrow<PrimaryContextExt<'input>> for TrueLiteralContext<'input>{
	fn borrow(&self) -> &PrimaryContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<PrimaryContextExt<'input>> for TrueLiteralContext<'input>{
	fn borrow_mut(&mut self) -> &mut PrimaryContextExt<'input> { &mut self.base }
}

impl<'input> PrimaryContextAttrs<'input> for TrueLiteralContext<'input> {}

impl<'input> TrueLiteralContextExt<'input>{
	fn new(ctx: &dyn PrimaryContextAttrs<'input>) -> Rc<PrimaryContextAll<'input>>  {
		Rc::new(
			PrimaryContextAll::TrueLiteralContext(
				BaseParserRuleContext::copy_from(ctx,TrueLiteralContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type FloatLiteralContext<'input> = BaseParserRuleContext<'input,FloatLiteralContextExt<'input>>;

pub trait FloatLiteralContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token FLOAT
	/// Returns `None` if there is no child corresponding to token FLOAT
	fn FLOAT(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_FLOAT, 0)
	}
}

impl<'input> FloatLiteralContextAttrs<'input> for FloatLiteralContext<'input>{}

pub struct FloatLiteralContextExt<'input>{
	base:PrimaryContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{FloatLiteralContextExt<'a>}

impl<'input> PlustParserContext<'input> for FloatLiteralContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for FloatLiteralContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_FloatLiteral(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for FloatLiteralContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_primary }
	//fn type_rule_index() -> usize where Self: Sized { RULE_primary }
}

impl<'input> Borrow<PrimaryContextExt<'input>> for FloatLiteralContext<'input>{
	fn borrow(&self) -> &PrimaryContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<PrimaryContextExt<'input>> for FloatLiteralContext<'input>{
	fn borrow_mut(&mut self) -> &mut PrimaryContextExt<'input> { &mut self.base }
}

impl<'input> PrimaryContextAttrs<'input> for FloatLiteralContext<'input> {}

impl<'input> FloatLiteralContextExt<'input>{
	fn new(ctx: &dyn PrimaryContextAttrs<'input>) -> Rc<PrimaryContextAll<'input>>  {
		Rc::new(
			PrimaryContextAll::FloatLiteralContext(
				BaseParserRuleContext::copy_from(ctx,FloatLiteralContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type MatchPrimaryContext<'input> = BaseParserRuleContext<'input,MatchPrimaryContextExt<'input>>;

pub trait MatchPrimaryContextAttrs<'input>: PlustParserContext<'input>{
	fn matchExpr(&self) -> Option<Rc<MatchExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
}

impl<'input> MatchPrimaryContextAttrs<'input> for MatchPrimaryContext<'input>{}

pub struct MatchPrimaryContextExt<'input>{
	base:PrimaryContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{MatchPrimaryContextExt<'a>}

impl<'input> PlustParserContext<'input> for MatchPrimaryContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for MatchPrimaryContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_MatchPrimary(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for MatchPrimaryContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_primary }
	//fn type_rule_index() -> usize where Self: Sized { RULE_primary }
}

impl<'input> Borrow<PrimaryContextExt<'input>> for MatchPrimaryContext<'input>{
	fn borrow(&self) -> &PrimaryContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<PrimaryContextExt<'input>> for MatchPrimaryContext<'input>{
	fn borrow_mut(&mut self) -> &mut PrimaryContextExt<'input> { &mut self.base }
}

impl<'input> PrimaryContextAttrs<'input> for MatchPrimaryContext<'input> {}

impl<'input> MatchPrimaryContextExt<'input>{
	fn new(ctx: &dyn PrimaryContextAttrs<'input>) -> Rc<PrimaryContextAll<'input>>  {
		Rc::new(
			PrimaryContextAll::MatchPrimaryContext(
				BaseParserRuleContext::copy_from(ctx,MatchPrimaryContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type IntLiteralContext<'input> = BaseParserRuleContext<'input,IntLiteralContextExt<'input>>;

pub trait IntLiteralContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token INT
	/// Returns `None` if there is no child corresponding to token INT
	fn INT(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_INT, 0)
	}
}

impl<'input> IntLiteralContextAttrs<'input> for IntLiteralContext<'input>{}

pub struct IntLiteralContextExt<'input>{
	base:PrimaryContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{IntLiteralContextExt<'a>}

impl<'input> PlustParserContext<'input> for IntLiteralContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for IntLiteralContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_IntLiteral(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for IntLiteralContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_primary }
	//fn type_rule_index() -> usize where Self: Sized { RULE_primary }
}

impl<'input> Borrow<PrimaryContextExt<'input>> for IntLiteralContext<'input>{
	fn borrow(&self) -> &PrimaryContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<PrimaryContextExt<'input>> for IntLiteralContext<'input>{
	fn borrow_mut(&mut self) -> &mut PrimaryContextExt<'input> { &mut self.base }
}

impl<'input> PrimaryContextAttrs<'input> for IntLiteralContext<'input> {}

impl<'input> IntLiteralContextExt<'input>{
	fn new(ctx: &dyn PrimaryContextAttrs<'input>) -> Rc<PrimaryContextAll<'input>>  {
		Rc::new(
			PrimaryContextAll::IntLiteralContext(
				BaseParserRuleContext::copy_from(ctx,IntLiteralContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type ParenthesizedExprContext<'input> = BaseParserRuleContext<'input,ParenthesizedExprContextExt<'input>>;

pub trait ParenthesizedExprContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token LEFT_PAREN
	/// Returns `None` if there is no child corresponding to token LEFT_PAREN
	fn LEFT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_LEFT_PAREN, 0)
	}
	fn expr(&self) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
	/// Retrieves first TerminalNode corresponding to token RIGHT_PAREN
	/// Returns `None` if there is no child corresponding to token RIGHT_PAREN
	fn RIGHT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_RIGHT_PAREN, 0)
	}
}

impl<'input> ParenthesizedExprContextAttrs<'input> for ParenthesizedExprContext<'input>{}

pub struct ParenthesizedExprContextExt<'input>{
	base:PrimaryContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{ParenthesizedExprContextExt<'a>}

impl<'input> PlustParserContext<'input> for ParenthesizedExprContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for ParenthesizedExprContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_ParenthesizedExpr(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for ParenthesizedExprContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_primary }
	//fn type_rule_index() -> usize where Self: Sized { RULE_primary }
}

impl<'input> Borrow<PrimaryContextExt<'input>> for ParenthesizedExprContext<'input>{
	fn borrow(&self) -> &PrimaryContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<PrimaryContextExt<'input>> for ParenthesizedExprContext<'input>{
	fn borrow_mut(&mut self) -> &mut PrimaryContextExt<'input> { &mut self.base }
}

impl<'input> PrimaryContextAttrs<'input> for ParenthesizedExprContext<'input> {}

impl<'input> ParenthesizedExprContextExt<'input>{
	fn new(ctx: &dyn PrimaryContextAttrs<'input>) -> Rc<PrimaryContextAll<'input>>  {
		Rc::new(
			PrimaryContextAll::ParenthesizedExprContext(
				BaseParserRuleContext::copy_from(ctx,ParenthesizedExprContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type NullLiteralContext<'input> = BaseParserRuleContext<'input,NullLiteralContextExt<'input>>;

pub trait NullLiteralContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token NULL
	/// Returns `None` if there is no child corresponding to token NULL
	fn NULL(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_NULL, 0)
	}
}

impl<'input> NullLiteralContextAttrs<'input> for NullLiteralContext<'input>{}

pub struct NullLiteralContextExt<'input>{
	base:PrimaryContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{NullLiteralContextExt<'a>}

impl<'input> PlustParserContext<'input> for NullLiteralContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for NullLiteralContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_NullLiteral(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for NullLiteralContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_primary }
	//fn type_rule_index() -> usize where Self: Sized { RULE_primary }
}

impl<'input> Borrow<PrimaryContextExt<'input>> for NullLiteralContext<'input>{
	fn borrow(&self) -> &PrimaryContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<PrimaryContextExt<'input>> for NullLiteralContext<'input>{
	fn borrow_mut(&mut self) -> &mut PrimaryContextExt<'input> { &mut self.base }
}

impl<'input> PrimaryContextAttrs<'input> for NullLiteralContext<'input> {}

impl<'input> NullLiteralContextExt<'input>{
	fn new(ctx: &dyn PrimaryContextAttrs<'input>) -> Rc<PrimaryContextAll<'input>>  {
		Rc::new(
			PrimaryContextAll::NullLiteralContext(
				BaseParserRuleContext::copy_from(ctx,NullLiteralContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type ArrayLiteralContext<'input> = BaseParserRuleContext<'input,ArrayLiteralContextExt<'input>>;

pub trait ArrayLiteralContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token LEFT_BRACKET
	/// Returns `None` if there is no child corresponding to token LEFT_BRACKET
	fn LEFT_BRACKET(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_LEFT_BRACKET, 0)
	}
	/// Retrieves first TerminalNode corresponding to token RIGHT_BRACKET
	/// Returns `None` if there is no child corresponding to token RIGHT_BRACKET
	fn RIGHT_BRACKET(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_RIGHT_BRACKET, 0)
	}
	fn arguments(&self) -> Option<Rc<ArgumentsContextAll<'input>>> where Self:Sized{
		self.child_of_type(0)
	}
}

impl<'input> ArrayLiteralContextAttrs<'input> for ArrayLiteralContext<'input>{}

pub struct ArrayLiteralContextExt<'input>{
	base:PrimaryContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{ArrayLiteralContextExt<'a>}

impl<'input> PlustParserContext<'input> for ArrayLiteralContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for ArrayLiteralContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_ArrayLiteral(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for ArrayLiteralContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_primary }
	//fn type_rule_index() -> usize where Self: Sized { RULE_primary }
}

impl<'input> Borrow<PrimaryContextExt<'input>> for ArrayLiteralContext<'input>{
	fn borrow(&self) -> &PrimaryContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<PrimaryContextExt<'input>> for ArrayLiteralContext<'input>{
	fn borrow_mut(&mut self) -> &mut PrimaryContextExt<'input> { &mut self.base }
}

impl<'input> PrimaryContextAttrs<'input> for ArrayLiteralContext<'input> {}

impl<'input> ArrayLiteralContextExt<'input>{
	fn new(ctx: &dyn PrimaryContextAttrs<'input>) -> Rc<PrimaryContextAll<'input>>  {
		Rc::new(
			PrimaryContextAll::ArrayLiteralContext(
				BaseParserRuleContext::copy_from(ctx,ArrayLiteralContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type FalseLiteralContext<'input> = BaseParserRuleContext<'input,FalseLiteralContextExt<'input>>;

pub trait FalseLiteralContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token FALSE
	/// Returns `None` if there is no child corresponding to token FALSE
	fn FALSE(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_FALSE, 0)
	}
}

impl<'input> FalseLiteralContextAttrs<'input> for FalseLiteralContext<'input>{}

pub struct FalseLiteralContextExt<'input>{
	base:PrimaryContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{FalseLiteralContextExt<'a>}

impl<'input> PlustParserContext<'input> for FalseLiteralContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for FalseLiteralContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_FalseLiteral(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for FalseLiteralContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_primary }
	//fn type_rule_index() -> usize where Self: Sized { RULE_primary }
}

impl<'input> Borrow<PrimaryContextExt<'input>> for FalseLiteralContext<'input>{
	fn borrow(&self) -> &PrimaryContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<PrimaryContextExt<'input>> for FalseLiteralContext<'input>{
	fn borrow_mut(&mut self) -> &mut PrimaryContextExt<'input> { &mut self.base }
}

impl<'input> PrimaryContextAttrs<'input> for FalseLiteralContext<'input> {}

impl<'input> FalseLiteralContextExt<'input>{
	fn new(ctx: &dyn PrimaryContextAttrs<'input>) -> Rc<PrimaryContextAll<'input>>  {
		Rc::new(
			PrimaryContextAll::FalseLiteralContext(
				BaseParserRuleContext::copy_from(ctx,FalseLiteralContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn primary(&mut self,)
	-> Result<Rc<PrimaryContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = PrimaryContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 22, RULE_primary);
        let mut _localctx: Rc<PrimaryContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			recog.base.set_state(238);
			recog.err_handler.sync(&mut recog.base)?;
			match recog.base.input.la(1) {
			Plust_INT 
				=> {
					let tmp = IntLiteralContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 1)?;
					_localctx = tmp;
					{
					recog.base.set_state(221);
					recog.base.match_token(Plust_INT,&mut recog.err_handler)?;

					}
				}

			Plust_FLOAT 
				=> {
					let tmp = FloatLiteralContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 2)?;
					_localctx = tmp;
					{
					recog.base.set_state(222);
					recog.base.match_token(Plust_FLOAT,&mut recog.err_handler)?;

					}
				}

			Plust_STRING 
				=> {
					let tmp = StringLiteralContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 3)?;
					_localctx = tmp;
					{
					recog.base.set_state(223);
					recog.base.match_token(Plust_STRING,&mut recog.err_handler)?;

					}
				}

			Plust_TRUE 
				=> {
					let tmp = TrueLiteralContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 4)?;
					_localctx = tmp;
					{
					recog.base.set_state(224);
					recog.base.match_token(Plust_TRUE,&mut recog.err_handler)?;

					}
				}

			Plust_FALSE 
				=> {
					let tmp = FalseLiteralContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 5)?;
					_localctx = tmp;
					{
					recog.base.set_state(225);
					recog.base.match_token(Plust_FALSE,&mut recog.err_handler)?;

					}
				}

			Plust_NULL 
				=> {
					let tmp = NullLiteralContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 6)?;
					_localctx = tmp;
					{
					recog.base.set_state(226);
					recog.base.match_token(Plust_NULL,&mut recog.err_handler)?;

					}
				}

			Plust_IDENTIFIER 
				=> {
					let tmp = VariablePrimaryContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 7)?;
					_localctx = tmp;
					{
					recog.base.set_state(227);
					recog.base.match_token(Plust_IDENTIFIER,&mut recog.err_handler)?;

					}
				}

			Plust_LEFT_PAREN 
				=> {
					let tmp = ParenthesizedExprContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 8)?;
					_localctx = tmp;
					{
					recog.base.set_state(228);
					recog.base.match_token(Plust_LEFT_PAREN,&mut recog.err_handler)?;

					/*InvokeRule expr*/
					recog.base.set_state(229);
					recog.expr_rec(0)?;

					recog.base.set_state(230);
					recog.base.match_token(Plust_RIGHT_PAREN,&mut recog.err_handler)?;

					}
				}

			Plust_LEFT_BRACKET 
				=> {
					let tmp = ArrayLiteralContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 9)?;
					_localctx = tmp;
					{
					recog.base.set_state(232);
					recog.base.match_token(Plust_LEFT_BRACKET,&mut recog.err_handler)?;

					recog.base.set_state(234);
					recog.err_handler.sync(&mut recog.base)?;
					_la = recog.base.input.la(1);
					if (((_la) & !0x3f) == 0 && ((1usize << _la) & 2359758) != 0) || ((((_la - 38)) & !0x3f) == 0 && ((1usize << (_la - 38)) & 36881) != 0) {
						{
						/*InvokeRule arguments*/
						recog.base.set_state(233);
						recog.arguments()?;

						}
					}

					recog.base.set_state(236);
					recog.base.match_token(Plust_RIGHT_BRACKET,&mut recog.err_handler)?;

					}
				}

			Plust_MATCH 
				=> {
					let tmp = MatchPrimaryContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 10)?;
					_localctx = tmp;
					{
					/*InvokeRule matchExpr*/
					recog.base.set_state(237);
					recog.matchExpr()?;

					}
				}

				_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- matchExpr ----------------
pub type MatchExprContextAll<'input> = MatchExprContext<'input>;


pub type MatchExprContext<'input> = BaseParserRuleContext<'input,MatchExprContextExt<'input>>;

#[derive(Clone)]
pub struct MatchExprContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> PlustParserContext<'input> for MatchExprContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for MatchExprContext<'input>{
		fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_matchExpr(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_matchExpr(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for MatchExprContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_matchExpr }
	//fn type_rule_index() -> usize where Self: Sized { RULE_matchExpr }
}
antlr4rust::tid!{MatchExprContextExt<'a>}

impl<'input> MatchExprContextExt<'input>{
	fn new(parent: Option<Rc<dyn PlustParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<MatchExprContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,MatchExprContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait MatchExprContextAttrs<'input>: PlustParserContext<'input> + BorrowMut<MatchExprContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token MATCH
/// Returns `None` if there is no child corresponding to token MATCH
fn MATCH(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_MATCH, 0)
}
/// Retrieves first TerminalNode corresponding to token LEFT_PAREN
/// Returns `None` if there is no child corresponding to token LEFT_PAREN
fn LEFT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_LEFT_PAREN, 0)
}
fn expr(&self) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves first TerminalNode corresponding to token RIGHT_PAREN
/// Returns `None` if there is no child corresponding to token RIGHT_PAREN
fn RIGHT_PAREN(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_RIGHT_PAREN, 0)
}
/// Retrieves first TerminalNode corresponding to token LEFT_BRACE
/// Returns `None` if there is no child corresponding to token LEFT_BRACE
fn LEFT_BRACE(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_LEFT_BRACE, 0)
}
/// Retrieves first TerminalNode corresponding to token RIGHT_BRACE
/// Returns `None` if there is no child corresponding to token RIGHT_BRACE
fn RIGHT_BRACE(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_RIGHT_BRACE, 0)
}
fn matchCase_all(&self) ->  Vec<Rc<MatchCaseContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn matchCase(&self, i: usize) -> Option<Rc<MatchCaseContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}

}

impl<'input> MatchExprContextAttrs<'input> for MatchExprContext<'input>{}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn matchExpr(&mut self,)
	-> Result<Rc<MatchExprContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = MatchExprContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 24, RULE_matchExpr);
        let mut _localctx: Rc<MatchExprContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(240);
			recog.base.match_token(Plust_MATCH,&mut recog.err_handler)?;

			recog.base.set_state(241);
			recog.base.match_token(Plust_LEFT_PAREN,&mut recog.err_handler)?;

			/*InvokeRule expr*/
			recog.base.set_state(242);
			recog.expr_rec(0)?;

			recog.base.set_state(243);
			recog.base.match_token(Plust_RIGHT_PAREN,&mut recog.err_handler)?;

			recog.base.set_state(244);
			recog.base.match_token(Plust_LEFT_BRACE,&mut recog.err_handler)?;

			recog.base.set_state(248);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while _la==Plust_CASE {
				{
				{
				/*InvokeRule matchCase*/
				recog.base.set_state(245);
				recog.matchCase()?;

				}
				}
				recog.base.set_state(250);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			recog.base.set_state(251);
			recog.base.match_token(Plust_RIGHT_BRACE,&mut recog.err_handler)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- matchCase ----------------
pub type MatchCaseContextAll<'input> = MatchCaseContext<'input>;


pub type MatchCaseContext<'input> = BaseParserRuleContext<'input,MatchCaseContextExt<'input>>;

#[derive(Clone)]
pub struct MatchCaseContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> PlustParserContext<'input> for MatchCaseContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for MatchCaseContext<'input>{
		fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_matchCase(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_matchCase(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for MatchCaseContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_matchCase }
	//fn type_rule_index() -> usize where Self: Sized { RULE_matchCase }
}
antlr4rust::tid!{MatchCaseContextExt<'a>}

impl<'input> MatchCaseContextExt<'input>{
	fn new(parent: Option<Rc<dyn PlustParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<MatchCaseContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,MatchCaseContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait MatchCaseContextAttrs<'input>: PlustParserContext<'input> + BorrowMut<MatchCaseContextExt<'input>>{

/// Retrieves first TerminalNode corresponding to token CASE
/// Returns `None` if there is no child corresponding to token CASE
fn CASE(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_CASE, 0)
}
fn pattern(&self) -> Option<Rc<PatternContextAll<'input>>> where Self:Sized{
	self.child_of_type(0)
}
/// Retrieves first TerminalNode corresponding to token FAT_ARROW
/// Returns `None` if there is no child corresponding to token FAT_ARROW
fn FAT_ARROW(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_FAT_ARROW, 0)
}
fn expr_all(&self) ->  Vec<Rc<ExprContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn expr(&self, i: usize) -> Option<Rc<ExprContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves first TerminalNode corresponding to token IF
/// Returns `None` if there is no child corresponding to token IF
fn IF(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_IF, 0)
}

}

impl<'input> MatchCaseContextAttrs<'input> for MatchCaseContext<'input>{}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn matchCase(&mut self,)
	-> Result<Rc<MatchCaseContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = MatchCaseContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 26, RULE_matchCase);
        let mut _localctx: Rc<MatchCaseContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			recog.base.set_state(253);
			recog.base.match_token(Plust_CASE,&mut recog.err_handler)?;

			/*InvokeRule pattern*/
			recog.base.set_state(254);
			recog.pattern()?;

			recog.base.set_state(257);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			if _la==Plust_IF {
				{
				recog.base.set_state(255);
				recog.base.match_token(Plust_IF,&mut recog.err_handler)?;

				/*InvokeRule expr*/
				recog.base.set_state(256);
				recog.expr_rec(0)?;

				}
			}

			recog.base.set_state(259);
			recog.base.match_token(Plust_FAT_ARROW,&mut recog.err_handler)?;

			/*InvokeRule expr*/
			recog.base.set_state(260);
			recog.expr_rec(0)?;

			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- pattern ----------------
pub type PatternContextAll<'input> = PatternContext<'input>;


pub type PatternContext<'input> = BaseParserRuleContext<'input,PatternContextExt<'input>>;

#[derive(Clone)]
pub struct PatternContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> PlustParserContext<'input> for PatternContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for PatternContext<'input>{
		fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.enter_every_rule(self)?;
			listener.enter_pattern(self);
			Ok(())
		}fn exit(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
			listener.exit_pattern(self);
			listener.exit_every_rule(self)?;
			Ok(())
		}
}

impl<'input> CustomRuleContext<'input> for PatternContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_pattern }
	//fn type_rule_index() -> usize where Self: Sized { RULE_pattern }
}
antlr4rust::tid!{PatternContextExt<'a>}

impl<'input> PatternContextExt<'input>{
	fn new(parent: Option<Rc<dyn PlustParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<PatternContextAll<'input>> {
		Rc::new(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,PatternContextExt{

				ph:PhantomData
			}),
		)
	}
}

pub trait PatternContextAttrs<'input>: PlustParserContext<'input> + BorrowMut<PatternContextExt<'input>>{

fn atomicPattern_all(&self) ->  Vec<Rc<AtomicPatternContextAll<'input>>> where Self:Sized{
	self.children_of_type()
}
fn atomicPattern(&self, i: usize) -> Option<Rc<AtomicPatternContextAll<'input>>> where Self:Sized{
	self.child_of_type(i)
}
/// Retrieves all `TerminalNode`s corresponding to token PIPE in current rule
fn PIPE_all(&self) -> Vec<Rc<TerminalNode<'input,PlustParserContextType>>>  where Self:Sized{
	self.children_of_type()
}
/// Retrieves 'i's TerminalNode corresponding to token PIPE, starting from 0.
/// Returns `None` if number of children corresponding to token PIPE is less or equal than `i`.
fn PIPE(&self, i: usize) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
	self.get_token(Plust_PIPE, i)
}

}

impl<'input> PatternContextAttrs<'input> for PatternContext<'input>{}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn pattern(&mut self,)
	-> Result<Rc<PatternContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = PatternContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 28, RULE_pattern);
        let mut _localctx: Rc<PatternContextAll> = _localctx;
		let mut _la: i32 = -1;
		let result: Result<(), ANTLRError> = (|| {

			//recog.base.enter_outer_alt(_localctx.clone(), 1)?;
			recog.base.enter_outer_alt(None, 1)?;
			{
			/*InvokeRule atomicPattern*/
			recog.base.set_state(262);
			recog.atomicPattern()?;

			recog.base.set_state(267);
			recog.err_handler.sync(&mut recog.base)?;
			_la = recog.base.input.la(1);
			while _la==Plust_PIPE {
				{
				{
				recog.base.set_state(263);
				recog.base.match_token(Plust_PIPE,&mut recog.err_handler)?;

				/*InvokeRule atomicPattern*/
				recog.base.set_state(264);
				recog.atomicPattern()?;

				}
				}
				recog.base.set_state(269);
				recog.err_handler.sync(&mut recog.base)?;
				_la = recog.base.input.la(1);
			}
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
//------------------- atomicPattern ----------------
#[derive(Debug)]
pub enum AtomicPatternContextAll<'input>{
	FalsePatternContext(FalsePatternContext<'input>),
	IntPatternContext(IntPatternContext<'input>),
	BindingPatternContext(BindingPatternContext<'input>),
	NullPatternContext(NullPatternContext<'input>),
	FloatPatternContext(FloatPatternContext<'input>),
	DefaultPatternContext(DefaultPatternContext<'input>),
	StringPatternContext(StringPatternContext<'input>),
	TruePatternContext(TruePatternContext<'input>),
Error(AtomicPatternContext<'input>)
}
antlr4rust::tid!{AtomicPatternContextAll<'a>}

impl<'input> antlr4rust::parser_rule_context::DerefSeal for AtomicPatternContextAll<'input>{}

impl<'input> PlustParserContext<'input> for AtomicPatternContextAll<'input>{}

impl<'input> Deref for AtomicPatternContextAll<'input>{
	type Target = dyn AtomicPatternContextAttrs<'input> + 'input;
	fn deref(&self) -> &Self::Target{
		use AtomicPatternContextAll::*;
		match self{
			FalsePatternContext(inner) => inner,
			IntPatternContext(inner) => inner,
			BindingPatternContext(inner) => inner,
			NullPatternContext(inner) => inner,
			FloatPatternContext(inner) => inner,
			DefaultPatternContext(inner) => inner,
			StringPatternContext(inner) => inner,
			TruePatternContext(inner) => inner,
Error(inner) => inner
		}
	}
}
impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for AtomicPatternContextAll<'input>{
    fn enter(&self, listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> { self.deref().enter(listener) }
    fn exit(&self, listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> { self.deref().exit(listener) }
}



pub type AtomicPatternContext<'input> = BaseParserRuleContext<'input,AtomicPatternContextExt<'input>>;

#[derive(Clone)]
pub struct AtomicPatternContextExt<'input>{
ph:PhantomData<&'input str>
}

impl<'input> PlustParserContext<'input> for AtomicPatternContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for AtomicPatternContext<'input>{
}

impl<'input> CustomRuleContext<'input> for AtomicPatternContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_atomicPattern }
	//fn type_rule_index() -> usize where Self: Sized { RULE_atomicPattern }
}
antlr4rust::tid!{AtomicPatternContextExt<'a>}

impl<'input> AtomicPatternContextExt<'input>{
	fn new(parent: Option<Rc<dyn PlustParserContext<'input> + 'input > >, invoking_state: i32) -> Rc<AtomicPatternContextAll<'input>> {
		Rc::new(
		AtomicPatternContextAll::Error(
			BaseParserRuleContext::new_parser_ctx(parent, invoking_state,AtomicPatternContextExt{

				ph:PhantomData
			}),
		)
		)
	}
}

pub trait AtomicPatternContextAttrs<'input>: PlustParserContext<'input> + BorrowMut<AtomicPatternContextExt<'input>>{


}

impl<'input> AtomicPatternContextAttrs<'input> for AtomicPatternContext<'input>{}

pub type FalsePatternContext<'input> = BaseParserRuleContext<'input,FalsePatternContextExt<'input>>;

pub trait FalsePatternContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token FALSE
	/// Returns `None` if there is no child corresponding to token FALSE
	fn FALSE(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_FALSE, 0)
	}
}

impl<'input> FalsePatternContextAttrs<'input> for FalsePatternContext<'input>{}

pub struct FalsePatternContextExt<'input>{
	base:AtomicPatternContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{FalsePatternContextExt<'a>}

impl<'input> PlustParserContext<'input> for FalsePatternContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for FalsePatternContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_FalsePattern(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for FalsePatternContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_atomicPattern }
	//fn type_rule_index() -> usize where Self: Sized { RULE_atomicPattern }
}

impl<'input> Borrow<AtomicPatternContextExt<'input>> for FalsePatternContext<'input>{
	fn borrow(&self) -> &AtomicPatternContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<AtomicPatternContextExt<'input>> for FalsePatternContext<'input>{
	fn borrow_mut(&mut self) -> &mut AtomicPatternContextExt<'input> { &mut self.base }
}

impl<'input> AtomicPatternContextAttrs<'input> for FalsePatternContext<'input> {}

impl<'input> FalsePatternContextExt<'input>{
	fn new(ctx: &dyn AtomicPatternContextAttrs<'input>) -> Rc<AtomicPatternContextAll<'input>>  {
		Rc::new(
			AtomicPatternContextAll::FalsePatternContext(
				BaseParserRuleContext::copy_from(ctx,FalsePatternContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type IntPatternContext<'input> = BaseParserRuleContext<'input,IntPatternContextExt<'input>>;

pub trait IntPatternContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token INT
	/// Returns `None` if there is no child corresponding to token INT
	fn INT(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_INT, 0)
	}
}

impl<'input> IntPatternContextAttrs<'input> for IntPatternContext<'input>{}

pub struct IntPatternContextExt<'input>{
	base:AtomicPatternContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{IntPatternContextExt<'a>}

impl<'input> PlustParserContext<'input> for IntPatternContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for IntPatternContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_IntPattern(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for IntPatternContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_atomicPattern }
	//fn type_rule_index() -> usize where Self: Sized { RULE_atomicPattern }
}

impl<'input> Borrow<AtomicPatternContextExt<'input>> for IntPatternContext<'input>{
	fn borrow(&self) -> &AtomicPatternContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<AtomicPatternContextExt<'input>> for IntPatternContext<'input>{
	fn borrow_mut(&mut self) -> &mut AtomicPatternContextExt<'input> { &mut self.base }
}

impl<'input> AtomicPatternContextAttrs<'input> for IntPatternContext<'input> {}

impl<'input> IntPatternContextExt<'input>{
	fn new(ctx: &dyn AtomicPatternContextAttrs<'input>) -> Rc<AtomicPatternContextAll<'input>>  {
		Rc::new(
			AtomicPatternContextAll::IntPatternContext(
				BaseParserRuleContext::copy_from(ctx,IntPatternContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type BindingPatternContext<'input> = BaseParserRuleContext<'input,BindingPatternContextExt<'input>>;

pub trait BindingPatternContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token IDENTIFIER
	/// Returns `None` if there is no child corresponding to token IDENTIFIER
	fn IDENTIFIER(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_IDENTIFIER, 0)
	}
}

impl<'input> BindingPatternContextAttrs<'input> for BindingPatternContext<'input>{}

pub struct BindingPatternContextExt<'input>{
	base:AtomicPatternContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{BindingPatternContextExt<'a>}

impl<'input> PlustParserContext<'input> for BindingPatternContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for BindingPatternContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_BindingPattern(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for BindingPatternContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_atomicPattern }
	//fn type_rule_index() -> usize where Self: Sized { RULE_atomicPattern }
}

impl<'input> Borrow<AtomicPatternContextExt<'input>> for BindingPatternContext<'input>{
	fn borrow(&self) -> &AtomicPatternContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<AtomicPatternContextExt<'input>> for BindingPatternContext<'input>{
	fn borrow_mut(&mut self) -> &mut AtomicPatternContextExt<'input> { &mut self.base }
}

impl<'input> AtomicPatternContextAttrs<'input> for BindingPatternContext<'input> {}

impl<'input> BindingPatternContextExt<'input>{
	fn new(ctx: &dyn AtomicPatternContextAttrs<'input>) -> Rc<AtomicPatternContextAll<'input>>  {
		Rc::new(
			AtomicPatternContextAll::BindingPatternContext(
				BaseParserRuleContext::copy_from(ctx,BindingPatternContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type NullPatternContext<'input> = BaseParserRuleContext<'input,NullPatternContextExt<'input>>;

pub trait NullPatternContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token NULL
	/// Returns `None` if there is no child corresponding to token NULL
	fn NULL(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_NULL, 0)
	}
}

impl<'input> NullPatternContextAttrs<'input> for NullPatternContext<'input>{}

pub struct NullPatternContextExt<'input>{
	base:AtomicPatternContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{NullPatternContextExt<'a>}

impl<'input> PlustParserContext<'input> for NullPatternContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for NullPatternContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_NullPattern(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for NullPatternContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_atomicPattern }
	//fn type_rule_index() -> usize where Self: Sized { RULE_atomicPattern }
}

impl<'input> Borrow<AtomicPatternContextExt<'input>> for NullPatternContext<'input>{
	fn borrow(&self) -> &AtomicPatternContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<AtomicPatternContextExt<'input>> for NullPatternContext<'input>{
	fn borrow_mut(&mut self) -> &mut AtomicPatternContextExt<'input> { &mut self.base }
}

impl<'input> AtomicPatternContextAttrs<'input> for NullPatternContext<'input> {}

impl<'input> NullPatternContextExt<'input>{
	fn new(ctx: &dyn AtomicPatternContextAttrs<'input>) -> Rc<AtomicPatternContextAll<'input>>  {
		Rc::new(
			AtomicPatternContextAll::NullPatternContext(
				BaseParserRuleContext::copy_from(ctx,NullPatternContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type FloatPatternContext<'input> = BaseParserRuleContext<'input,FloatPatternContextExt<'input>>;

pub trait FloatPatternContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token FLOAT
	/// Returns `None` if there is no child corresponding to token FLOAT
	fn FLOAT(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_FLOAT, 0)
	}
}

impl<'input> FloatPatternContextAttrs<'input> for FloatPatternContext<'input>{}

pub struct FloatPatternContextExt<'input>{
	base:AtomicPatternContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{FloatPatternContextExt<'a>}

impl<'input> PlustParserContext<'input> for FloatPatternContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for FloatPatternContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_FloatPattern(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for FloatPatternContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_atomicPattern }
	//fn type_rule_index() -> usize where Self: Sized { RULE_atomicPattern }
}

impl<'input> Borrow<AtomicPatternContextExt<'input>> for FloatPatternContext<'input>{
	fn borrow(&self) -> &AtomicPatternContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<AtomicPatternContextExt<'input>> for FloatPatternContext<'input>{
	fn borrow_mut(&mut self) -> &mut AtomicPatternContextExt<'input> { &mut self.base }
}

impl<'input> AtomicPatternContextAttrs<'input> for FloatPatternContext<'input> {}

impl<'input> FloatPatternContextExt<'input>{
	fn new(ctx: &dyn AtomicPatternContextAttrs<'input>) -> Rc<AtomicPatternContextAll<'input>>  {
		Rc::new(
			AtomicPatternContextAll::FloatPatternContext(
				BaseParserRuleContext::copy_from(ctx,FloatPatternContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type DefaultPatternContext<'input> = BaseParserRuleContext<'input,DefaultPatternContextExt<'input>>;

pub trait DefaultPatternContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token UNDERSCORE
	/// Returns `None` if there is no child corresponding to token UNDERSCORE
	fn UNDERSCORE(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_UNDERSCORE, 0)
	}
}

impl<'input> DefaultPatternContextAttrs<'input> for DefaultPatternContext<'input>{}

pub struct DefaultPatternContextExt<'input>{
	base:AtomicPatternContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{DefaultPatternContextExt<'a>}

impl<'input> PlustParserContext<'input> for DefaultPatternContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for DefaultPatternContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_DefaultPattern(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for DefaultPatternContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_atomicPattern }
	//fn type_rule_index() -> usize where Self: Sized { RULE_atomicPattern }
}

impl<'input> Borrow<AtomicPatternContextExt<'input>> for DefaultPatternContext<'input>{
	fn borrow(&self) -> &AtomicPatternContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<AtomicPatternContextExt<'input>> for DefaultPatternContext<'input>{
	fn borrow_mut(&mut self) -> &mut AtomicPatternContextExt<'input> { &mut self.base }
}

impl<'input> AtomicPatternContextAttrs<'input> for DefaultPatternContext<'input> {}

impl<'input> DefaultPatternContextExt<'input>{
	fn new(ctx: &dyn AtomicPatternContextAttrs<'input>) -> Rc<AtomicPatternContextAll<'input>>  {
		Rc::new(
			AtomicPatternContextAll::DefaultPatternContext(
				BaseParserRuleContext::copy_from(ctx,DefaultPatternContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type StringPatternContext<'input> = BaseParserRuleContext<'input,StringPatternContextExt<'input>>;

pub trait StringPatternContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token STRING
	/// Returns `None` if there is no child corresponding to token STRING
	fn STRING(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_STRING, 0)
	}
}

impl<'input> StringPatternContextAttrs<'input> for StringPatternContext<'input>{}

pub struct StringPatternContextExt<'input>{
	base:AtomicPatternContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{StringPatternContextExt<'a>}

impl<'input> PlustParserContext<'input> for StringPatternContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for StringPatternContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_StringPattern(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for StringPatternContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_atomicPattern }
	//fn type_rule_index() -> usize where Self: Sized { RULE_atomicPattern }
}

impl<'input> Borrow<AtomicPatternContextExt<'input>> for StringPatternContext<'input>{
	fn borrow(&self) -> &AtomicPatternContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<AtomicPatternContextExt<'input>> for StringPatternContext<'input>{
	fn borrow_mut(&mut self) -> &mut AtomicPatternContextExt<'input> { &mut self.base }
}

impl<'input> AtomicPatternContextAttrs<'input> for StringPatternContext<'input> {}

impl<'input> StringPatternContextExt<'input>{
	fn new(ctx: &dyn AtomicPatternContextAttrs<'input>) -> Rc<AtomicPatternContextAll<'input>>  {
		Rc::new(
			AtomicPatternContextAll::StringPatternContext(
				BaseParserRuleContext::copy_from(ctx,StringPatternContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

pub type TruePatternContext<'input> = BaseParserRuleContext<'input,TruePatternContextExt<'input>>;

pub trait TruePatternContextAttrs<'input>: PlustParserContext<'input>{
	/// Retrieves first TerminalNode corresponding to token TRUE
	/// Returns `None` if there is no child corresponding to token TRUE
	fn TRUE(&self) -> Option<Rc<TerminalNode<'input,PlustParserContextType>>> where Self:Sized{
		self.get_token(Plust_TRUE, 0)
	}
}

impl<'input> TruePatternContextAttrs<'input> for TruePatternContext<'input>{}

pub struct TruePatternContextExt<'input>{
	base:AtomicPatternContextExt<'input>,
	ph:PhantomData<&'input str>
}

antlr4rust::tid!{TruePatternContextExt<'a>}

impl<'input> PlustParserContext<'input> for TruePatternContext<'input>{}

impl<'input,'a> Listenable<dyn PlustListener<'input> + 'a> for TruePatternContext<'input>{
	fn enter(&self,listener: &mut (dyn PlustListener<'input> + 'a)) -> Result<(), ANTLRError> {
		listener.enter_every_rule(self)?;
		listener.enter_TruePattern(self);
		Ok(())
	}
}

impl<'input> CustomRuleContext<'input> for TruePatternContextExt<'input>{
	type TF = LocalTokenFactory<'input>;
	type Ctx = PlustParserContextType;
	fn get_rule_index(&self) -> usize { RULE_atomicPattern }
	//fn type_rule_index() -> usize where Self: Sized { RULE_atomicPattern }
}

impl<'input> Borrow<AtomicPatternContextExt<'input>> for TruePatternContext<'input>{
	fn borrow(&self) -> &AtomicPatternContextExt<'input> { &self.base }
}
impl<'input> BorrowMut<AtomicPatternContextExt<'input>> for TruePatternContext<'input>{
	fn borrow_mut(&mut self) -> &mut AtomicPatternContextExt<'input> { &mut self.base }
}

impl<'input> AtomicPatternContextAttrs<'input> for TruePatternContext<'input> {}

impl<'input> TruePatternContextExt<'input>{
	fn new(ctx: &dyn AtomicPatternContextAttrs<'input>) -> Rc<AtomicPatternContextAll<'input>>  {
		Rc::new(
			AtomicPatternContextAll::TruePatternContext(
				BaseParserRuleContext::copy_from(ctx,TruePatternContextExt{
        			base: ctx.borrow().clone(),
        			ph:PhantomData
				})
			)
		)
	}
}

impl<'input, I> PlustParser<'input, I>
where
    I: TokenStream<'input, TF = LocalTokenFactory<'input> > + TidAble<'input>,
{
	pub fn atomicPattern(&mut self,)
	-> Result<Rc<AtomicPatternContextAll<'input>>,ANTLRError> {
		let mut recog = self;
		let _parentctx = recog.ctx.take();
		let mut _localctx = AtomicPatternContextExt::new(_parentctx.clone(), recog.base.get_state());
        recog.base.enter_rule(_localctx.clone(), 30, RULE_atomicPattern);
        let mut _localctx: Rc<AtomicPatternContextAll> = _localctx;
		let result: Result<(), ANTLRError> = (|| {

			recog.base.set_state(278);
			recog.err_handler.sync(&mut recog.base)?;
			match recog.base.input.la(1) {
			Plust_INT 
				=> {
					let tmp = IntPatternContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 1)?;
					_localctx = tmp;
					{
					recog.base.set_state(270);
					recog.base.match_token(Plust_INT,&mut recog.err_handler)?;

					}
				}

			Plust_FLOAT 
				=> {
					let tmp = FloatPatternContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 2)?;
					_localctx = tmp;
					{
					recog.base.set_state(271);
					recog.base.match_token(Plust_FLOAT,&mut recog.err_handler)?;

					}
				}

			Plust_STRING 
				=> {
					let tmp = StringPatternContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 3)?;
					_localctx = tmp;
					{
					recog.base.set_state(272);
					recog.base.match_token(Plust_STRING,&mut recog.err_handler)?;

					}
				}

			Plust_TRUE 
				=> {
					let tmp = TruePatternContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 4)?;
					_localctx = tmp;
					{
					recog.base.set_state(273);
					recog.base.match_token(Plust_TRUE,&mut recog.err_handler)?;

					}
				}

			Plust_FALSE 
				=> {
					let tmp = FalsePatternContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 5)?;
					_localctx = tmp;
					{
					recog.base.set_state(274);
					recog.base.match_token(Plust_FALSE,&mut recog.err_handler)?;

					}
				}

			Plust_NULL 
				=> {
					let tmp = NullPatternContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 6)?;
					_localctx = tmp;
					{
					recog.base.set_state(275);
					recog.base.match_token(Plust_NULL,&mut recog.err_handler)?;

					}
				}

			Plust_UNDERSCORE 
				=> {
					let tmp = DefaultPatternContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 7)?;
					_localctx = tmp;
					{
					recog.base.set_state(276);
					recog.base.match_token(Plust_UNDERSCORE,&mut recog.err_handler)?;

					}
				}

			Plust_IDENTIFIER 
				=> {
					let tmp = BindingPatternContextExt::new(&**_localctx);
					recog.base.enter_outer_alt(Some(tmp.clone()), 8)?;
					_localctx = tmp;
					{
					recog.base.set_state(277);
					recog.base.match_token(Plust_IDENTIFIER,&mut recog.err_handler)?;

					}
				}

				_ => Err(ANTLRError::NoAltError(NoViableAltError::new(&mut recog.base)))?
			}
			Ok(())
		})();
		match result {
		Ok(_)=>{},
        Err(e @ ANTLRError::FallThrough(_)) => return Err(e),
		Err(ref re) => {
				//_localctx.exception = re;
				recog.err_handler.report_error(&mut recog.base, re);
				recog.err_handler.recover(&mut recog.base, re)?;
			}
		}
		recog.base.exit_rule()?;

		Ok(_localctx)
	}
}
	lazy_static!{
    static ref _ATN: Arc<ATN> =
        Arc::new(ATNDeserializer::new(None).deserialize(&mut _serializedATN.iter()));
    static ref _decision_to_DFA: Arc<Vec<antlr4rust::RwLock<DFA>>> = {
        let mut dfa = Vec::new();
        let size = _ATN.decision_to_state.len() as i32;
        for i in 0..size {
            dfa.push(DFA::new(
                _ATN.clone(),
                _ATN.get_decision_state(i),
                i,
            ).into())
        }
        Arc::new(dfa)
    };
	static ref _serializedATN: Vec<i32> = vec![
		4, 1, 53, 281, 2, 0, 7, 0, 2, 1, 7, 1, 2, 2, 7, 2, 2, 3, 7, 3, 2, 4, 7, 
		4, 2, 5, 7, 5, 2, 6, 7, 6, 2, 7, 7, 7, 2, 8, 7, 8, 2, 9, 7, 9, 2, 10, 
		7, 10, 2, 11, 7, 11, 2, 12, 7, 12, 2, 13, 7, 13, 2, 14, 7, 14, 2, 15, 
		7, 15, 1, 0, 1, 0, 1, 0, 1, 0, 1, 1, 5, 1, 38, 8, 1, 10, 1, 12, 1, 41, 
		9, 1, 1, 1, 1, 1, 5, 1, 45, 8, 1, 10, 1, 12, 1, 48, 9, 1, 1, 1, 1, 1, 
		1, 2, 5, 2, 53, 8, 2, 10, 2, 12, 2, 56, 9, 2, 1, 2, 5, 2, 59, 8, 2, 10, 
		2, 12, 2, 62, 9, 2, 1, 2, 1, 2, 1, 3, 1, 3, 1, 3, 1, 3, 5, 3, 70, 8, 3, 
		10, 3, 12, 3, 73, 9, 3, 1, 3, 1, 3, 1, 4, 1, 4, 1, 4, 1, 4, 1, 4, 1, 4, 
		1, 4, 1, 4, 3, 4, 85, 8, 4, 1, 4, 1, 4, 1, 4, 1, 4, 1, 4, 3, 4, 92, 8, 
		4, 1, 4, 1, 4, 1, 4, 1, 4, 1, 4, 3, 4, 99, 8, 4, 1, 4, 3, 4, 102, 8, 4, 
		1, 5, 1, 5, 1, 5, 1, 5, 3, 5, 108, 8, 5, 1, 5, 1, 5, 1, 5, 1, 6, 1, 6, 
		1, 6, 5, 6, 116, 8, 6, 10, 6, 12, 6, 119, 9, 6, 1, 7, 1, 7, 5, 7, 123, 
		8, 7, 10, 7, 12, 7, 126, 9, 7, 1, 7, 1, 7, 1, 8, 1, 8, 1, 8, 1, 8, 3, 
		8, 134, 8, 8, 1, 8, 1, 8, 1, 8, 1, 8, 1, 8, 1, 8, 1, 8, 1, 8, 3, 8, 144, 
		8, 8, 1, 8, 1, 8, 1, 8, 1, 8, 1, 8, 1, 8, 1, 8, 1, 8, 1, 8, 1, 8, 1, 8, 
		1, 8, 1, 8, 1, 8, 1, 8, 1, 8, 3, 8, 162, 8, 8, 1, 8, 1, 8, 1, 8, 1, 8, 
		1, 8, 3, 8, 169, 8, 8, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 3, 9, 177, 
		8, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 
		1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 1, 9, 
		1, 9, 3, 9, 203, 8, 9, 1, 9, 1, 9, 1, 9, 1, 9, 5, 9, 209, 8, 9, 10, 9, 
		12, 9, 212, 9, 9, 1, 10, 1, 10, 1, 10, 5, 10, 217, 8, 10, 10, 10, 12, 
		10, 220, 9, 10, 1, 11, 1, 11, 1, 11, 1, 11, 1, 11, 1, 11, 1, 11, 1, 11, 
		1, 11, 1, 11, 1, 11, 1, 11, 1, 11, 3, 11, 235, 8, 11, 1, 11, 1, 11, 3, 
		11, 239, 8, 11, 1, 12, 1, 12, 1, 12, 1, 12, 1, 12, 1, 12, 5, 12, 247, 
		8, 12, 10, 12, 12, 12, 250, 9, 12, 1, 12, 1, 12, 1, 13, 1, 13, 1, 13, 
		1, 13, 3, 13, 258, 8, 13, 1, 13, 1, 13, 1, 13, 1, 14, 1, 14, 1, 14, 5, 
		14, 266, 8, 14, 10, 14, 12, 14, 269, 9, 14, 1, 15, 1, 15, 1, 15, 1, 15, 
		1, 15, 1, 15, 1, 15, 1, 15, 3, 15, 279, 8, 15, 1, 15, 0, 1, 18, 16, 0, 
		2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 0, 4, 2, 0, 47, 
		47, 51, 52, 1, 0, 49, 50, 2, 0, 33, 34, 36, 37, 1, 0, 31, 32, 321, 0, 
		32, 1, 0, 0, 0, 2, 39, 1, 0, 0, 0, 4, 54, 1, 0, 0, 0, 6, 65, 1, 0, 0, 
		0, 8, 101, 1, 0, 0, 0, 10, 103, 1, 0, 0, 0, 12, 112, 1, 0, 0, 0, 14, 120, 
		1, 0, 0, 0, 16, 168, 1, 0, 0, 0, 18, 176, 1, 0, 0, 0, 20, 213, 1, 0, 0, 
		0, 22, 238, 1, 0, 0, 0, 24, 240, 1, 0, 0, 0, 26, 253, 1, 0, 0, 0, 28, 
		262, 1, 0, 0, 0, 30, 278, 1, 0, 0, 0, 32, 33, 5, 20, 0, 0, 33, 34, 5, 
		3, 0, 0, 34, 35, 5, 46, 0, 0, 35, 1, 1, 0, 0, 0, 36, 38, 3, 0, 0, 0, 37, 
		36, 1, 0, 0, 0, 38, 41, 1, 0, 0, 0, 39, 37, 1, 0, 0, 0, 39, 40, 1, 0, 
		0, 0, 40, 42, 1, 0, 0, 0, 41, 39, 1, 0, 0, 0, 42, 46, 3, 6, 3, 0, 43, 
		45, 3, 10, 5, 0, 44, 43, 1, 0, 0, 0, 45, 48, 1, 0, 0, 0, 46, 44, 1, 0, 
		0, 0, 46, 47, 1, 0, 0, 0, 47, 49, 1, 0, 0, 0, 48, 46, 1, 0, 0, 0, 49, 
		50, 5, 0, 0, 1, 50, 3, 1, 0, 0, 0, 51, 53, 3, 0, 0, 0, 52, 51, 1, 0, 0, 
		0, 53, 56, 1, 0, 0, 0, 54, 52, 1, 0, 0, 0, 54, 55, 1, 0, 0, 0, 55, 60, 
		1, 0, 0, 0, 56, 54, 1, 0, 0, 0, 57, 59, 3, 10, 5, 0, 58, 57, 1, 0, 0, 
		0, 59, 62, 1, 0, 0, 0, 60, 58, 1, 0, 0, 0, 60, 61, 1, 0, 0, 0, 61, 63, 
		1, 0, 0, 0, 62, 60, 1, 0, 0, 0, 63, 64, 5, 0, 0, 1, 64, 5, 1, 0, 0, 0, 
		65, 66, 5, 24, 0, 0, 66, 67, 5, 53, 0, 0, 67, 71, 5, 40, 0, 0, 68, 70, 
		3, 8, 4, 0, 69, 68, 1, 0, 0, 0, 70, 73, 1, 0, 0, 0, 71, 69, 1, 0, 0, 0, 
		71, 72, 1, 0, 0, 0, 72, 74, 1, 0, 0, 0, 73, 71, 1, 0, 0, 0, 74, 75, 5, 
		41, 0, 0, 75, 7, 1, 0, 0, 0, 76, 77, 5, 25, 0, 0, 77, 102, 3, 14, 7, 0, 
		78, 79, 5, 26, 0, 0, 79, 102, 3, 14, 7, 0, 80, 84, 5, 27, 0, 0, 81, 82, 
		5, 38, 0, 0, 82, 83, 5, 53, 0, 0, 83, 85, 5, 39, 0, 0, 84, 81, 1, 0, 0, 
		0, 84, 85, 1, 0, 0, 0, 85, 86, 1, 0, 0, 0, 86, 102, 3, 14, 7, 0, 87, 91, 
		5, 28, 0, 0, 88, 89, 5, 38, 0, 0, 89, 90, 5, 53, 0, 0, 90, 92, 5, 39, 
		0, 0, 91, 88, 1, 0, 0, 0, 91, 92, 1, 0, 0, 0, 92, 93, 1, 0, 0, 0, 93, 
		102, 3, 14, 7, 0, 94, 98, 5, 29, 0, 0, 95, 96, 5, 38, 0, 0, 96, 97, 5, 
		53, 0, 0, 97, 99, 5, 39, 0, 0, 98, 95, 1, 0, 0, 0, 98, 99, 1, 0, 0, 0, 
		99, 100, 1, 0, 0, 0, 100, 102, 3, 14, 7, 0, 101, 76, 1, 0, 0, 0, 101, 
		78, 1, 0, 0, 0, 101, 80, 1, 0, 0, 0, 101, 87, 1, 0, 0, 0, 101, 94, 1, 
		0, 0, 0, 102, 9, 1, 0, 0, 0, 103, 104, 5, 13, 0, 0, 104, 105, 5, 53, 0, 
		0, 105, 107, 5, 38, 0, 0, 106, 108, 3, 12, 6, 0, 107, 106, 1, 0, 0, 0, 
		107, 108, 1, 0, 0, 0, 108, 109, 1, 0, 0, 0, 109, 110, 5, 39, 0, 0, 110, 
		111, 3, 14, 7, 0, 111, 11, 1, 0, 0, 0, 112, 117, 5, 53, 0, 0, 113, 114, 
		5, 44, 0, 0, 114, 116, 5, 53, 0, 0, 115, 113, 1, 0, 0, 0, 116, 119, 1, 
		0, 0, 0, 117, 115, 1, 0, 0, 0, 117, 118, 1, 0, 0, 0, 118, 13, 1, 0, 0, 
		0, 119, 117, 1, 0, 0, 0, 120, 124, 5, 40, 0, 0, 121, 123, 3, 16, 8, 0, 
		122, 121, 1, 0, 0, 0, 123, 126, 1, 0, 0, 0, 124, 122, 1, 0, 0, 0, 124, 
		125, 1, 0, 0, 0, 125, 127, 1, 0, 0, 0, 126, 124, 1, 0, 0, 0, 127, 128, 
		5, 41, 0, 0, 128, 15, 1, 0, 0, 0, 129, 130, 5, 14, 0, 0, 130, 133, 5, 
		53, 0, 0, 131, 132, 5, 35, 0, 0, 132, 134, 3, 18, 9, 0, 133, 131, 1, 0, 
		0, 0, 133, 134, 1, 0, 0, 0, 134, 135, 1, 0, 0, 0, 135, 169, 5, 46, 0, 
		0, 136, 137, 5, 11, 0, 0, 137, 138, 5, 38, 0, 0, 138, 139, 3, 18, 9, 0, 
		139, 140, 5, 39, 0, 0, 140, 143, 3, 16, 8, 0, 141, 142, 5, 12, 0, 0, 142, 
		144, 3, 16, 8, 0, 143, 141, 1, 0, 0, 0, 143, 144, 1, 0, 0, 0, 144, 169, 
		1, 0, 0, 0, 145, 146, 5, 15, 0, 0, 146, 147, 5, 38, 0, 0, 147, 148, 3, 
		18, 9, 0, 148, 149, 5, 39, 0, 0, 149, 150, 3, 16, 8, 0, 150, 169, 1, 0, 
		0, 0, 151, 152, 5, 16, 0, 0, 152, 153, 5, 38, 0, 0, 153, 154, 5, 53, 0, 
		0, 154, 155, 5, 17, 0, 0, 155, 156, 3, 18, 9, 0, 156, 157, 5, 39, 0, 0, 
		157, 158, 3, 16, 8, 0, 158, 169, 1, 0, 0, 0, 159, 161, 5, 19, 0, 0, 160, 
		162, 3, 18, 9, 0, 161, 160, 1, 0, 0, 0, 161, 162, 1, 0, 0, 0, 162, 163, 
		1, 0, 0, 0, 163, 169, 5, 46, 0, 0, 164, 169, 3, 14, 7, 0, 165, 166, 3, 
		18, 9, 0, 166, 167, 5, 46, 0, 0, 167, 169, 1, 0, 0, 0, 168, 129, 1, 0, 
		0, 0, 168, 136, 1, 0, 0, 0, 168, 145, 1, 0, 0, 0, 168, 151, 1, 0, 0, 0, 
		168, 159, 1, 0, 0, 0, 168, 164, 1, 0, 0, 0, 168, 165, 1, 0, 0, 0, 169, 
		17, 1, 0, 0, 0, 170, 171, 6, 9, -1, 0, 171, 172, 5, 50, 0, 0, 172, 177, 
		3, 18, 9, 10, 173, 174, 5, 18, 0, 0, 174, 177, 3, 18, 9, 9, 175, 177, 
		3, 22, 11, 0, 176, 170, 1, 0, 0, 0, 176, 173, 1, 0, 0, 0, 176, 175, 1, 
		0, 0, 0, 177, 210, 1, 0, 0, 0, 178, 179, 10, 8, 0, 0, 179, 180, 7, 0, 
		0, 0, 180, 209, 3, 18, 9, 9, 181, 182, 10, 7, 0, 0, 182, 183, 7, 1, 0, 
		0, 183, 209, 3, 18, 9, 8, 184, 185, 10, 6, 0, 0, 185, 186, 7, 2, 0, 0, 
		186, 209, 3, 18, 9, 7, 187, 188, 10, 5, 0, 0, 188, 189, 7, 3, 0, 0, 189, 
		209, 3, 18, 9, 6, 190, 191, 10, 4, 0, 0, 191, 192, 5, 9, 0, 0, 192, 209, 
		3, 18, 9, 5, 193, 194, 10, 3, 0, 0, 194, 195, 5, 10, 0, 0, 195, 209, 3, 
		18, 9, 4, 196, 197, 10, 2, 0, 0, 197, 198, 5, 35, 0, 0, 198, 209, 3, 18, 
		9, 2, 199, 200, 10, 12, 0, 0, 200, 202, 5, 38, 0, 0, 201, 203, 3, 20, 
		10, 0, 202, 201, 1, 0, 0, 0, 202, 203, 1, 0, 0, 0, 203, 204, 1, 0, 0, 
		0, 204, 209, 5, 39, 0, 0, 205, 206, 10, 11, 0, 0, 206, 207, 5, 45, 0, 
		0, 207, 209, 5, 53, 0, 0, 208, 178, 1, 0, 0, 0, 208, 181, 1, 0, 0, 0, 
		208, 184, 1, 0, 0, 0, 208, 187, 1, 0, 0, 0, 208, 190, 1, 0, 0, 0, 208, 
		193, 1, 0, 0, 0, 208, 196, 1, 0, 0, 0, 208, 199, 1, 0, 0, 0, 208, 205, 
		1, 0, 0, 0, 209, 212, 1, 0, 0, 0, 210, 208, 1, 0, 0, 0, 210, 211, 1, 0, 
		0, 0, 211, 19, 1, 0, 0, 0, 212, 210, 1, 0, 0, 0, 213, 218, 3, 18, 9, 0, 
		214, 215, 5, 44, 0, 0, 215, 217, 3, 18, 9, 0, 216, 214, 1, 0, 0, 0, 217, 
		220, 1, 0, 0, 0, 218, 216, 1, 0, 0, 0, 218, 219, 1, 0, 0, 0, 219, 21, 
		1, 0, 0, 0, 220, 218, 1, 0, 0, 0, 221, 239, 5, 2, 0, 0, 222, 239, 5, 1, 
		0, 0, 223, 239, 5, 3, 0, 0, 224, 239, 5, 6, 0, 0, 225, 239, 5, 7, 0, 0, 
		226, 239, 5, 8, 0, 0, 227, 239, 5, 53, 0, 0, 228, 229, 5, 38, 0, 0, 229, 
		230, 3, 18, 9, 0, 230, 231, 5, 39, 0, 0, 231, 239, 1, 0, 0, 0, 232, 234, 
		5, 42, 0, 0, 233, 235, 3, 20, 10, 0, 234, 233, 1, 0, 0, 0, 234, 235, 1, 
		0, 0, 0, 235, 236, 1, 0, 0, 0, 236, 239, 5, 43, 0, 0, 237, 239, 3, 24, 
		12, 0, 238, 221, 1, 0, 0, 0, 238, 222, 1, 0, 0, 0, 238, 223, 1, 0, 0, 
		0, 238, 224, 1, 0, 0, 0, 238, 225, 1, 0, 0, 0, 238, 226, 1, 0, 0, 0, 238, 
		227, 1, 0, 0, 0, 238, 228, 1, 0, 0, 0, 238, 232, 1, 0, 0, 0, 238, 237, 
		1, 0, 0, 0, 239, 23, 1, 0, 0, 0, 240, 241, 5, 21, 0, 0, 241, 242, 5, 38, 
		0, 0, 242, 243, 3, 18, 9, 0, 243, 244, 5, 39, 0, 0, 244, 248, 5, 40, 0, 
		0, 245, 247, 3, 26, 13, 0, 246, 245, 1, 0, 0, 0, 247, 250, 1, 0, 0, 0, 
		248, 246, 1, 0, 0, 0, 248, 249, 1, 0, 0, 0, 249, 251, 1, 0, 0, 0, 250, 
		248, 1, 0, 0, 0, 251, 252, 5, 41, 0, 0, 252, 25, 1, 0, 0, 0, 253, 254, 
		5, 22, 0, 0, 254, 257, 3, 28, 14, 0, 255, 256, 5, 11, 0, 0, 256, 258, 
		3, 18, 9, 0, 257, 255, 1, 0, 0, 0, 257, 258, 1, 0, 0, 0, 258, 259, 1, 
		0, 0, 0, 259, 260, 5, 30, 0, 0, 260, 261, 3, 18, 9, 0, 261, 27, 1, 0, 
		0, 0, 262, 267, 3, 30, 15, 0, 263, 264, 5, 48, 0, 0, 264, 266, 3, 30, 
		15, 0, 265, 263, 1, 0, 0, 0, 266, 269, 1, 0, 0, 0, 267, 265, 1, 0, 0, 
		0, 267, 268, 1, 0, 0, 0, 268, 29, 1, 0, 0, 0, 269, 267, 1, 0, 0, 0, 270, 
		279, 5, 2, 0, 0, 271, 279, 5, 1, 0, 0, 272, 279, 5, 3, 0, 0, 273, 279, 
		5, 6, 0, 0, 274, 279, 5, 7, 0, 0, 275, 279, 5, 8, 0, 0, 276, 279, 5, 23, 
		0, 0, 277, 279, 5, 53, 0, 0, 278, 270, 1, 0, 0, 0, 278, 271, 1, 0, 0, 
		0, 278, 272, 1, 0, 0, 0, 278, 273, 1, 0, 0, 0, 278, 274, 1, 0, 0, 0, 278, 
		275, 1, 0, 0, 0, 278, 276, 1, 0, 0, 0, 278, 277, 1, 0, 0, 0, 279, 31, 
		1, 0, 0, 0, 27, 39, 46, 54, 60, 71, 84, 91, 98, 101, 107, 117, 124, 133, 
		143, 161, 168, 176, 202, 208, 210, 218, 234, 238, 248, 257, 267, 278
	];
}
