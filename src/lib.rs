#![doc = include_str!("../README.md")]

pub mod ast;
pub mod builtins;
pub mod cellref;
pub mod evaluator;
pub mod parser;
pub mod range;
pub mod tokenizer;

pub use ast::Expr;
pub use evaluator::{evaluate, DataContext, Value};
pub use parser::Parser;
