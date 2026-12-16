use crate::ast::{ConfigValue, Expr, Item};
use std::collections::{BTreeMap, HashMap};

const OCTAL_RADIX: u32 = 8;
const REQUIRED_BINARY_ARGS: usize = 2;
const ZERO_INT: i64 = 0;

/// Вычисляет список элементов верхнего уровня в итоговое значение YAML.
pub fn evaluate_items(items: &[Item]) -> Result<Option<ConfigValue>, String> {
    let mut constants: HashMap<String, ConfigValue> = HashMap::new();
    let mut root_value: Option<ConfigValue> = None;

    for item in items {
        match item {
            Item::ConstDecl { name, expr } => {
                let val = eval_expr(expr, &constants)?;
                constants.insert(name.clone(), val);
            }
            Item::Value(expr) => {
                let val = eval_expr(expr, &constants)?;
                root_value = Some(val);
            }
        }
    }
    Ok(root_value)
}

fn eval_expr(expr: &Expr, constants: &HashMap<String, ConfigValue>) -> Result<ConfigValue, String> {
    match expr {
        Expr::OctNumber(raw) => parse_octal(raw).map(ConfigValue::Number),
        Expr::Ident(name) => lookup_ident(name, constants),
        Expr::Dict(entries) => eval_dict(entries, constants),
        Expr::ConstCalc { op, args } => eval_const_calc(op, args, constants),
    }
}

fn parse_octal(raw: &str) -> Result<i64, String> {
    let digits = raw.strip_prefix("00").or_else(|| raw.strip_prefix('0')).unwrap_or(raw);
    let parsed = i64::from_str_radix(digits, OCTAL_RADIX)
        .map_err(|err| format!("Invalid octal literal '{raw}': {err}"))?;
    Ok(parsed)
}

fn lookup_ident(name: &str, constants: &HashMap<String, ConfigValue>) -> Result<ConfigValue, String> {
    constants
        .get(name)
        .cloned()
        .ok_or_else(|| format!("Undefined identifier '{name}'"))
}

fn eval_dict(
    entries: &[(String, Expr)],
    constants: &HashMap<String, ConfigValue>,
) -> Result<ConfigValue, String> {
    let mut map = BTreeMap::new();
    for (key, val_expr) in entries {
        let evaluated = eval_expr(val_expr, constants)?;
        map.insert(key.clone(), evaluated);
    }
    Ok(ConfigValue::Dict(map))
}

fn eval_const_calc(
    op: &str,
    args: &[Expr],
    constants: &HashMap<String, ConfigValue>,
) -> Result<ConfigValue, String> {
    if args.len() != REQUIRED_BINARY_ARGS {
        return Err(format!(
            "Operation '{op}' expects {} arguments, got {}",
            REQUIRED_BINARY_ARGS,
            args.len()
        ));
    }
    let lhs = expect_number(&eval_expr(&args[0], constants)?, op)?;
    let rhs = expect_number(&eval_expr(&args[1], constants)?, op)?;
    apply_op(op, lhs, rhs).map(ConfigValue::Number)
}

fn expect_number(val: &ConfigValue, op: &str) -> Result<i64, String> {
    match val {
        ConfigValue::Number(num) => Ok(*num),
        ConfigValue::Dict(_) => Err(format!("Operation '{op}' requires numeric arguments")),
    }
}

fn apply_op(op: &str, lhs: i64, rhs: i64) -> Result<i64, String> {
    match op {
        "+" => lhs
            .checked_add(rhs)
            .ok_or_else(|| "Integer overflow in addition".to_string()),
        "pow" => {
            if rhs < ZERO_INT {
                return Err("Negative exponent is not supported in pow".to_string());
            }
            let exp = u32::try_from(rhs)
                .map_err(|_| "Exponent is out of range for pow".to_string())?;
            lhs.checked_pow(exp)
                .ok_or_else(|| "Integer overflow in pow".to_string())
        }
        _ => Err(format!("Unsupported constant operation '{op}'")),
    }
}