use super::*;

// ── 9a: records ───────────────────────────────────────────────────────

#[test]
fn test_typecheck_record_construction_and_field_read_valid() {
    let src =
        "型 点 ｛ 整数 ｘ； 整数 ｙ； ｝点 ｐ ＝ 点 ｛ ｘ：１、ｙ：２ ｝；整数 結果 ＝ ｐ：：ｘ；";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_field_read_unknown_field() {
    let src = "型 点 ｛ 整数 ｘ； ｝点 ｐ ＝ 点 ｛ ｘ：１ ｝；整数 結果 ＝ ｐ：：ｚ；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UnknownField { field, .. } if field == "ｚ"));
}

#[test]
fn test_typecheck_field_read_on_non_record_value() {
    let ast = parse("整数 値 ＝ ５；整数 結果 ＝ 値：：ｘ；");
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(
        err,
        TypeError::NotARecord {
            got: HikariType::Int,
            ..
        }
    ));
}

#[test]
fn test_typecheck_record_construction_missing_field() {
    let src = "型 点 ｛ 整数 ｘ； 整数 ｙ； ｝点 ｐ ＝ 点 ｛ ｘ：１ ｝；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::MissingField { field, .. } if field == "ｙ"));
}

#[test]
fn test_typecheck_record_construction_extra_field() {
    let src = "型 点 ｛ 整数 ｘ； ｝点 ｐ ＝ 点 ｛ ｘ：１、ｚ：２ ｝；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UnknownField { field, .. } if field == "ｚ"));
}

#[test]
fn test_typecheck_record_construction_field_type_mismatch() {
    let src = "型 点 ｛ 整数 ｘ； ｝点 ｐ ＝ 点 ｛ ｘ：「あ」 ｝；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    match err {
        TypeError::FieldTypeMismatch { expected, got, .. } => {
            assert_eq!(*expected, HikariType::Int);
            assert_eq!(*got, HikariType::String);
        }
        other => panic!("expected FieldTypeMismatch, got {:?}", other),
    }
}

#[test]
fn test_typecheck_field_assign_happy_path() {
    let src = "型 点 ｛ 整数 ｘ； ｝点 ｐ ＝ 点 ｛ ｘ：１ ｝；ｐ：：ｘ ＝ ９；";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_field_assign_wrong_value_type() {
    let src = "型 点 ｛ 整数 ｘ； ｝点 ｐ ＝ 点 ｛ ｘ：１ ｝；ｐ：：ｘ ＝ 「あ」；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    match err {
        TypeError::FieldTypeMismatch { expected, got, .. } => {
            assert_eq!(*expected, HikariType::Int);
            assert_eq!(*got, HikariType::String);
        }
        other => panic!("expected FieldTypeMismatch, got {:?}", other),
    }
}

#[test]
fn test_typecheck_undeclared_type_in_construction() {
    let src = "点 ｐ ＝ 点 ｛ ｘ：１ ｝；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredType(n, _) if n == "点"));
}

#[test]
fn test_typecheck_undeclared_type_in_var_decl() {
    let src = "型 点 ｛ 整数 ｘ； ｝存在しない ｐ ＝ 点 ｛ ｘ：１ ｝；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredType(n, _) if n == "存在しない"));
}

// ── 9b: enums and pattern matching ──────────────────────────────────

#[test]
fn test_typecheck_variant_construction_happy_path() {
    let src = "構造 結果 ｛ 成功（整数）、 異常（文字列） ｝結果 値 ＝ 成功（１）；";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_variant_construction_zero_payload() {
    let src = "構造 信号 ｛ 赤、 黄、 青 ｝信号 値 ＝ 赤（）；";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_variant_construction_wrong_arg_count() {
    let src = "構造 結果 ｛ 成功（整数） ｝結果 値 ＝ 成功（）；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(
        err,
        TypeError::ArgCountMismatch {
            expected: 1,
            got: 0,
            ..
        }
    ));
}

#[test]
fn test_typecheck_variant_construction_wrong_arg_type() {
    let src = "構造 結果 ｛ 成功（整数） ｝結果 値 ＝ 成功（「あ」）；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(
        err,
        TypeError::ArgTypeMismatch {
            param: HikariType::Int,
            got: HikariType::String,
            ..
        }
    ));
}

#[test]
fn test_typecheck_duplicate_enum_variant_across_enums() {
    let src = "構造 結果 ｛ 成功 ｝構造 状態 ｛ 成功 ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::DuplicateEnumVariant { variant, .. } if variant == "成功"));
}

#[test]
fn test_typecheck_match_exhaustive_is_ok() {
    let src = "構造 信号 ｛ 赤、 青 ｝信号 値 ＝ 赤（）；照合 値 ｛ 赤（） ならば ｛ 印刷（１）； ｝ 青（） ならば ｛ 印刷（２）； ｝ ｝";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_match_non_exhaustive_lists_missing_variant() {
    let src = "構造 信号 ｛ 赤、 黄、 青 ｝信号 値 ＝ 赤（）；照合 値 ｛ 赤（） ならば ｛ 印刷（１）； ｝ ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    match &err {
        TypeError::NonExhaustiveMatch(info) => {
            assert_eq!(info.missing, vec!["黄".to_string(), "青".to_string()]);
        }
        other => panic!("expected NonExhaustiveMatch, got {:?}", other),
    }
    assert!(err.to_string().contains("黄"));
    assert!(err.to_string().contains("青"));
}

#[test]
fn test_typecheck_match_duplicate_arm() {
    let src = "構造 信号 ｛ 赤、 青 ｝信号 値 ＝ 赤（）；照合 値 ｛ 赤（） ならば ｛ ｝ 赤（） ならば ｛ ｝ 青（） ならば ｛ ｝ ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::DuplicateMatchArm { variant, .. } if variant == "赤"));
}

#[test]
fn test_typecheck_match_arm_from_different_enum_is_undeclared_variant() {
    let src = "構造 信号 ｛ 赤、 青 ｝構造 状態 ｛ 開始 ｝信号 値 ＝ 赤（）；照合 値 ｛ 赤（） ならば ｛ ｝ 開始（） ならば ｛ ｝ ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(
        err,
        TypeError::UndeclaredEnumVariant { enum_name, variant, .. }
        if enum_name == "信号" && variant == "開始"
    ));
}

#[test]
fn test_typecheck_match_arm_wrong_binder_count() {
    let src = "構造 結果 ｛ 成功（整数） ｝結果 値 ＝ 成功（１）；照合 値 ｛ 成功（ａ、ｂ） ならば ｛ ｝ ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(
        err,
        TypeError::ArgCountMismatch {
            expected: 1,
            got: 2,
            ..
        }
    ));
}

#[test]
fn test_typecheck_match_on_non_enum_value() {
    let src = "整数 値 ＝ ５；照合 値 ｛ ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(
        err,
        TypeError::NotAnEnum {
            got: HikariType::Int,
            ..
        }
    ));
}

#[test]
fn test_typecheck_match_arm_binder_scoped_to_its_own_arm() {
    let src = "構造 結果 ｛ 成功（整数）、 異常（文字列） ｝結果 値 ＝ 成功（１）；照合 値 ｛ 成功（ｎ） ならば ｛ 印刷（ｎ）； ｝ 異常（ｅ） ならば ｛ 印刷（ｎ）； ｝ ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredVariable(n, _) if n == "ｎ"));
}

#[test]
fn test_typecheck_match_binder_not_visible_after_match() {
    let src = "構造 結果 ｛ 成功（整数） ｝結果 値 ＝ 成功（１）；照合 値 ｛ 成功（ｎ） ならば ｛ 印刷（ｎ）； ｝ ｝印刷（ｎ）；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredVariable(n, _) if n == "ｎ"));
}

#[test]
fn test_typecheck_void_call_result_cannot_be_used_as_value() {
    let src = "関数 表示（整数 Ａ）ー＞ 無 ｛ 印刷（Ａ）； ｝整数 結果 ＝ 表示（５）；";
    let err = TypeChecker::new().check(&parse(src)).unwrap_err();
    assert!(matches!(err, TypeError::VoidValueUsed { .. }));
}

// ── 15a: 省略可＜T＞ — option type ────────────────────────────────────

#[test]
fn test_typecheck_option_var_decl_with_aru() {
    let src = "省略可＜整数＞ ｖ ＝ 有る（４２）；";
    assert!(TypeChecker::new().check(&parse(src)).is_ok());
}

#[test]
fn test_typecheck_option_var_decl_with_nashi() {
    // 無し() is compatible with any 省略可＜T＞ at the declaration site.
    let src = "省略可＜整数＞ ｖ ＝ 無し（）；";
    assert!(TypeChecker::new().check(&parse(src)).is_ok());
}

#[test]
fn test_typecheck_option_match_exhaustive() {
    let src = "省略可＜整数＞ ｖ ＝ 有る（１）；\
               照合 ｖ ｛\
                 有る（ｎ） ならば ｛ 印刷（ｎ）； ｝\
                 無し（） ならば ｛ 印刷（０）； ｝\
               ｝";
    assert!(TypeChecker::new().check(&parse(src)).is_ok());
}

#[test]
fn test_typecheck_option_match_binder_has_inner_type() {
    // The binder in 有る(ｎ) must have the inner type (整数).
    let src = "省略可＜整数＞ ｖ ＝ 有る（１）；\
               照合 ｖ ｛\
                 有る（ｎ） ならば ｛ 整数 ｗ ＝ ｎ ＋ １；印刷（ｗ）； ｝\
                 無し（） ならば ｛ 印刷（０）； ｝\
               ｝";
    assert!(TypeChecker::new().check(&parse(src)).is_ok());
}

#[test]
fn test_typecheck_option_match_missing_arm_is_error() {
    let src = "省略可＜整数＞ ｖ ＝ 有る（１）；\
               照合 ｖ ｛ 有る（ｎ） ならば ｛ 印刷（ｎ）； ｝ ｝";
    let err = TypeChecker::new().check(&parse(src)).unwrap_err();
    assert!(matches!(err, TypeError::NonExhaustiveMatch(_)));
}

#[test]
fn test_typecheck_option_return_nashi_from_option_function() {
    let src = "関数 なし取得（）ー＞省略可＜整数＞｛ 返す 無し（）； ｝";
    assert!(TypeChecker::new().check(&parse(src)).is_ok());
}

#[test]
fn test_typecheck_option_match_exhaustive_counts_as_returning() {
    // After 14a, an exhaustive 照合 where both arms return counts as
    // always returning — so no MissingReturn even without a trailing 返す.
    let src = "関数 開梱（省略可＜整数＞ ｖ）ー＞整数｛\
                 照合 ｖ ｛\
                   有る（ｎ） ならば ｛ 返す ｎ； ｝\
                   無し（） ならば ｛ 返す ０； ｝\
                 ｝\
               ｝";
    assert!(TypeChecker::new().check(&parse(src)).is_ok());
}

#[test]
fn test_typecheck_option_type_mismatch_is_error() {
    // 有る(「文字列」) cannot be assigned to 省略可＜整数＞.
    let src = "省略可＜整数＞ ｖ ＝ 有る（「文字列」）；";
    let err = TypeChecker::new().check(&parse(src)).unwrap_err();
    assert!(matches!(err, TypeError::VarDeclMismatch { .. }));
}

// ── 22a: 結果＜T、E＞ — result type ──────────────────────────────────────

#[test]
fn test_typecheck_result_success_constructor() {
    let src = "結果＜整数、文字列＞ ｒ ＝ 成功（４２）；";
    assert!(TypeChecker::new().check(&parse(src)).is_ok());
}

#[test]
fn test_typecheck_result_failure_constructor() {
    let src = "結果＜整数、文字列＞ ｒ ＝ 失敗（「エラー」）；";
    assert!(TypeChecker::new().check(&parse(src)).is_ok());
}

#[test]
fn test_typecheck_result_match_exhaustive() {
    let src = "結果＜整数、文字列＞ ｒ ＝ 成功（１）；\
               照合 ｒ ｛\
                 成功（ｎ） ならば ｛ 印刷（ｎ）； ｝\
                 失敗（ｅ） ならば ｛ 印刷（ｅ）； ｝\
               ｝";
    assert!(TypeChecker::new().check(&parse(src)).is_ok());
}

#[test]
fn test_typecheck_result_match_non_exhaustive() {
    let src = "結果＜整数、文字列＞ ｒ ＝ 成功（１）；\
               照合 ｒ ｛\
                 成功（ｎ） ならば ｛ 印刷（ｎ）； ｝\
               ｝";
    let err = TypeChecker::new().check(&parse(src)).unwrap_err();
    assert!(matches!(err, TypeError::NonExhaustiveMatch(_)));
}

#[test]
fn test_typecheck_question_operator_ok() {
    let src = "関数 割る（整数 Ａ、整数 Ｂ）ー＞ 結果＜整数、文字列＞ ｛\
                 もし Ｂ ＝＝ ０ ならば ｛ 返す 失敗（「ゼロ除算」）； ｝\
                 返す 成功（Ａ ／ Ｂ）；\
               ｝\
               関数 計算（）ー＞ 結果＜整数、文字列＞ ｛\
                 整数 ｖ ＝ 割る（１０、２）？；\
                 返す 成功（ｖ）；\
               ｝";
    assert!(TypeChecker::new().check(&parse(src)).is_ok());
}

#[test]
fn test_typecheck_question_on_non_result_errors() {
    let src = "関数 テスト（）ー＞ 結果＜整数、文字列＞ ｛\
                 整数 ｖ ＝ ４２；\
                 整数 ｗ ＝ ｖ？；\
                 返す 成功（ｗ）；\
               ｝";
    let err = TypeChecker::new().check(&parse(src)).unwrap_err();
    assert!(matches!(err, TypeError::QuestionOnNonResult { .. }));
}

#[test]
fn test_typecheck_question_outside_result_fn_errors() {
    let src = "関数 テスト（結果＜整数、文字列＞ ｒ）ー＞ 整数 ｛\
                 整数 ｖ ＝ ｒ？；\
                 返す ｖ；\
               ｝";
    let err = TypeChecker::new().check(&parse(src)).unwrap_err();
    assert!(matches!(err, TypeError::QuestionOutsideResultFn { .. }));
}

// ── 22b: generic type declarations ────────────────────────────────────────

#[test]
fn test_typecheck_generic_type_decl_parsed_ok() {
    let src = "型 ペア＜Ｔ＞ ｛ Ｔ 最初； Ｔ 二番； ｝";
    assert!(TypeChecker::new().check(&parse(src)).is_ok());
}

#[test]
fn test_typecheck_generic_enum_decl_parsed_ok() {
    let src = "構造 選択＜Ａ、Ｂ＞ ｛ 左（Ａ）、 右（Ｂ） ｝";
    assert!(TypeChecker::new().check(&parse(src)).is_ok());
}

// ── 22c: nested function not supported ────────────────────────────────────

#[test]
fn test_typecheck_nested_function_is_error() {
    let src = "関数 外側（）ー＞ 無 ｛\
                 関数 内側（）ー＞ 無 ｛ ｝\
               ｝";
    let err = TypeChecker::new().check(&parse(src)).unwrap_err();
    assert!(matches!(err, TypeError::NestedFunctionNotSupported { .. }));
}

// ── 26: recursive/forward-referenced records, validated enum payloads
//        (KNOWN_ISSUES #8 and #9) ────────────────────────────────────────

#[test]
fn test_typecheck_record_recursive_option_field() {
    // A linked-list-shaped record: a field referencing 省略可＜Self＞.
    let src = "型 節 ｛ 整数 値； 省略可＜節＞ 次； ｝";
    assert!(TypeChecker::new().check(&parse(src)).is_ok());
}

#[test]
fn test_typecheck_records_mutual_forward_reference_a_before_b() {
    // Ａ references Ｂ, declared afterwards — must not fail as "Ｂ not yet declared".
    let src = "型 Ａ ｛ Ｂ ｂ； ｝型 Ｂ ｛ 整数 ｎ； ｝";
    assert!(TypeChecker::new().check(&parse(src)).is_ok());
}

#[test]
fn test_typecheck_records_mutual_forward_reference_b_before_a() {
    // Same pair, opposite declaration order — forward-reference is order-independent.
    let src = "型 Ｂ ｛ 整数 ｎ； ｝型 Ａ ｛ Ｂ ｂ； ｝";
    assert!(TypeChecker::new().check(&parse(src)).is_ok());
}

#[test]
fn test_typecheck_record_field_of_truly_undeclared_type_still_errors() {
    // The pre-pass placeholder for 節 itself must not mask a genuinely
    // undeclared field type on some other name.
    let src = "型 節 ｛ 存在しない型 値； ｝";
    let err = TypeChecker::new().check(&parse(src)).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredType(n, _) if n == "存在しない型"));
}

#[test]
fn test_typecheck_enum_variant_undeclared_payload_type_is_error() {
    // KNOWN_ISSUES #9: a variant payload of an undeclared type must now be
    // rejected at the declaration site, not silently accepted.
    let src = "構造 包み ｛ 中身（存在しない型） ｝";
    let err = TypeChecker::new().check(&parse(src)).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredType(n, _) if n == "存在しない型"));
}

#[test]
fn test_typecheck_recursive_enum_tree_still_ok() {
    // KNOWN_ISSUES #8: recursive enums must keep working once payload types
    // are actually validated (they used to "work" only because EnumDecl
    // skipped validation entirely).
    let src = "構造 木 ｛ 葉（整数）、枝（木、木） ｝";
    assert!(TypeChecker::new().check(&parse(src)).is_ok());
}
