use crate::ast::ConfigValue;

const INDENT_STEP: usize = 2;
const INITIAL_INDENT: usize = 0;

/// Форматирует вычисленное значение конфигурации в строку YAML.
pub fn to_yaml(value: &ConfigValue) -> String {
    let mut out = String::new();
    write_value(&mut out, value, INITIAL_INDENT);
    out
}

fn write_value(out: &mut String, value: &ConfigValue, indent: usize) {
    match value {
        ConfigValue::Number(num) => {
            out.push_str(&num.to_string());
            out.push('\n');
        }
        ConfigValue::Dict(map) => {
            let pad = " ".repeat(indent);
            for (key, val) in map {
                match val {
                    ConfigValue::Number(num) => {
                        out.push_str(&format!("{pad}{key}: {num}\n"));
                    }
                    ConfigValue::Dict(_) => {
                        out.push_str(&format!("{pad}{key}:\n"));
                        write_value(out, val, indent + INDENT_STEP);
                    }
                }
            }
        }
    }
}