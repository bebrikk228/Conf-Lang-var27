use conf_lang_v27::translate_to_yaml;

const OCT_TEN_RAW: &str = "0012";
const OCT_TEN_DEC: &str = "10";
const OCT_SEVEN_RAW: &str = "007";
const OCT_SEVEN_DEC: &str = "7";
const SUM_TEN_FIVE: &str = "15";
const POW_THREE_TWO: &str = "9";

#[test]
fn parses_octal_numbers_and_comments() {
    let input = format!(
        "# Однострочный комментарий\n\
         ([\n\
           first: {OCT_TEN_RAW},\n\
           second: {OCT_SEVEN_RAW},\n\
         ])"
    );
    let yaml = translate_to_yaml(&input).expect("valid octal config should translate");
    assert!(yaml.contains(&format!("first: {OCT_TEN_DEC}")));
    assert!(yaml.contains(&format!("second: {OCT_SEVEN_DEC}")));
}

#[test]
fn evaluates_constants_and_prefix_expressions() {
    let input = "\
        base_val 0012\n\
        exp_base 003\n\
        ([\n\
          sum_res: ^{ + base_val 005 },\n\
          pow_res: ^{ pow exp_base 002 },\n\
          nested_expr: ^{ + ^{ pow 002 003 } 002 },\n\
        ])";
    let yaml = translate_to_yaml(input).expect("constants and expressions should evaluate");
    assert!(yaml.contains(&format!("sum_res: {SUM_TEN_FIVE}")));
    assert!(yaml.contains(&format!("pow_res: {POW_THREE_TWO}")));
    assert!(yaml.contains("nested_expr: 10"));
}

#[test]
fn supports_nested_dictionaries_and_empty_dict() {
    let input = "\
        ([\n\
          empty_section: ([]),\n\
          service: ([\n\
            network: ([\n\
              port: 0012,\n\
            ]),\n\
          ]),\n\
        ])";
    let yaml = translate_to_yaml(input).expect("nested dictionaries should translate");
    assert!(yaml.contains("empty_section:"));
    assert!(yaml.contains("service:\n  network:\n    port: 10"));
}

#[test]
fn rejects_invalid_syntax_and_undefined_ident() {
    let bad_syntax = "([ broken_entry ])";
    assert!(translate_to_yaml(bad_syntax).is_err());

    let unknown_ident = "([ item: missing_const, ])";
    assert!(translate_to_yaml(unknown_ident).is_err());

    let neg_pow = "([ item: ^{ pow 002 -1 }, ])";
    assert!(translate_to_yaml(neg_pow).is_err());
}