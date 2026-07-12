use super::*;

// ── #7 fix: 辞書 keys must be 文字列 ─────────────────────────────────────
//
// Value::Map is a HashMap<String, Value> at runtime (src/compiler/value.rs),
// so a non-文字列 key type must be rejected at type-check time rather than
// crashing the VM on the first insert (docs/KNOWN_ISSUES.md #7).

#[test]
fn test_typecheck_map_int_key_rejected_on_empty_literal() {
    // The error must fire at the type-annotation site, even with no insert.
    let src = "辞書＜整数、文字列＞ ｍ ＝ ｛｝；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    match err {
        TypeError::InvalidMapKeyType { got, .. } => {
            assert_eq!(got, HikariType::Int);
        }
        other => panic!("expected InvalidMapKeyType, got {:?}", other),
    }
}

#[test]
fn test_typecheck_map_bool_key_rejected() {
    let src = "辞書＜真偽、整数＞ ｍ ＝ ｛｝；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    match err {
        TypeError::InvalidMapKeyType { got, .. } => {
            assert_eq!(got, HikariType::Bool);
        }
        other => panic!("expected InvalidMapKeyType, got {:?}", other),
    }
}

#[test]
fn test_typecheck_map_float_key_rejected() {
    let src = "辞書＜小数、整数＞ ｍ ＝ ｛｝；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::InvalidMapKeyType { .. }));
}

#[test]
fn test_typecheck_map_bad_key_type_rejected_in_fn_param() {
    let src = "関数 使う（辞書＜整数、文字列＞ ｍ）ー＞ 無 ｛ ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::InvalidMapKeyType { .. }));
}

#[test]
fn test_typecheck_map_bad_key_type_rejected_in_record_field() {
    let src = "型 箱 ｛ 辞書＜整数、文字列＞ ｍ； ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::InvalidMapKeyType { .. }));
}

// ── Regression: 文字列-keyed maps (of any value type) keep working ──────

#[test]
fn test_typecheck_map_string_key_int_value_still_valid() {
    let src = "辞書＜文字列、整数＞ ｍ ＝ ｛｝；";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_map_string_key_with_insert_still_valid() {
    let src = "辞書＜文字列、整数＞ ｍ ＝ ｛｝；ｍ【「あ」】 ＝ １；";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_map_string_key_nested_map_value_still_valid() {
    let src = "辞書＜文字列、辞書＜文字列、整数＞＞ ｍ ＝ ｛｝；";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_map_string_key_record_value_still_valid() {
    let src = "型 点 ｛ 整数 ｘ； ｝辞書＜文字列、点＞ ｍ ＝ ｛｝；";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}
