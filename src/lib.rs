// src/lib.rs
pub mod ast;
pub mod eval;
pub mod yaml;

use crate::eval::evaluate_items;
use crate::yaml::to_yaml;
use crate::ast::{Expr, Item};
use pest::iterators::Pair;
use pest::Parser;
use pest_derive::Parser;

/// Парсер учебного конфигурационного языка Варианта №27.
#[derive(Parser)]
#[grammar = "grammar.pest"]
pub struct CfgParser;

/// Транслирует исходный текст конфигурации в строку формата YAML.
pub fn translate_to_yaml(input: &str) -> Result<String, String> {
    let pairs = CfgParser::parse(Rule::file, input)
        .map_err(|err| format!("Syntax error:\n{err}"))?;
    let items = build_items(pairs)?;
    let evaluated = evaluate_items(&items)?;
    match evaluated {
        Some(val) => Ok(to_yaml(&val)),
        None => Ok(String::new()),
    }
}

fn build_items(pairs: pest::iterators::Pairs<'_, Rule>) -> Result<Vec<Item>, String> {
    let mut items = Vec::new();
    for pair in pairs {
        if pair.as_rule() == Rule::file {
            for inner in pair.into_inner() {
                if let Some(item) = parse_top_item(inner)? {
                    items.push(item);
                }
            }
        }
    }
    Ok(items)
}

fn parse_top_item(pair: Pair<'_, Rule>) -> Result<Option<Item>, String> {
    match pair.as_rule() {
        Rule::statement => parse_statement(pair),
        Rule::EOI => Ok(None),
        _ => Ok(None),
    }
}

fn parse_statement(pair: Pair<'_, Rule>) -> Result<Option<Item>, String> {
    for inner in pair.into_inner() {
        match inner.as_rule() {
            Rule::comment => return Ok(None),
            Rule::const_decl => return parse_const_decl(inner).map(Some),
            Rule::value => return parse_value(inner).map(|v| Some(Item::Value(v))),
            _ => {}
        }
    }
    Ok(None)
}

fn parse_const_decl(pair: Pair<'_, Rule>) -> Result<Item, String> {
    let mut inner = pair.into_inner();
    let name = inner
        .next()
        .ok_or_else(|| "Missing constant name".to_string())?
        .as_str()
        .to_string();
    let val_pair = inner
        .next()
        .ok_or_else(|| "Missing constant value".to_string())?;
    let expr = parse_value(val_pair)?;
    Ok(Item::ConstDecl { name, expr })
}

fn parse_value(pair: Pair<'_, Rule>) -> Result<Expr, String> {
    let inner = pair
        .into_inner()
        .next()
        .ok_or_else(|| "Empty value expression".to_string())?;
    match inner.as_rule() {
        Rule::oct_number => Ok(Expr::OctNumber(inner.as_str().to_string())),
        Rule::ident => Ok(Expr::Ident(inner.as_str().to_string())),
        Rule::dict => parse_dict(inner),
        Rule::const_expr => parse_const_expr(inner),
        other => Err(format!("Unexpected value rule: {other:?}")),
    }
}

fn parse_dict(pair: Pair<'_, Rule>) -> Result<Expr, String> {
    let mut entries = Vec::new();
    for entry in pair.into_inner() {
        if entry.as_rule() == Rule::dict_entry {
            let mut parts = entry.into_inner();
            let key = parts
                .next()
                .ok_or_else(|| "Missing dictionary key".to_string())?
                .as_str()
                .to_string();
            let val_pair = parts
                .next()
                .ok_or_else(|| "Missing dictionary value".to_string())?;
            entries.push((key, parse_value(val_pair)?));
        }
    }
    Ok(Expr::Dict(entries))
}

fn parse_const_expr(pair: Pair<'_, Rule>) -> Result<Expr, String> {
    let mut inner = pair.into_inner();
    let op_pair = inner
        .next()
        .ok_or_else(|| "Missing constant operation".to_string())?;
    let op = op_pair.as_str().to_string();
    let mut args = Vec::new();
    for arg in inner {
        args.push(parse_arg(arg)?);
    }
    Ok(Expr::ConstCalc { op, args })
}

fn parse_arg(pair: Pair<'_, Rule>) -> Result<Expr, String> {
    let inner = pair
        .into_inner()
        .next()
        .ok_or_else(|| "Empty expression argument".to_string())?;
    match inner.as_rule() {
        Rule::oct_number => Ok(Expr::OctNumber(inner.as_str().to_string())),
        Rule::ident => Ok(Expr::Ident(inner.as_str().to_string())),
        Rule::const_expr => parse_const_expr(inner),
        other => Err(format!("Unexpected argument rule: {other:?}")),
    }
}