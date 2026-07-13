use super::*;

#[test]
fn test_typecheck_for_range_valid() {
    let src = "繰り返す カウンタ ＝ ０ から ５ ならば ｛ 印刷（カウンタ）； ｝";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_for_range_non_int_bound() {
    let src = "繰り返す カウンタ ＝ 「あ」 から ５ ならば ｛ 印刷（カウンタ）； ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::ArgTypeMismatch { .. }));
}

#[test]
fn test_typecheck_for_each_valid() {
    let src = "整数列 数字 ＝ 【１、２、３】；各 要素 ： 数字 ならば ｛ 印刷（要素）； ｝";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_for_each_non_array() {
    let src = "整数 数字 ＝ ５；各 要素 ： 数字 ならば ｛ 印刷（要素）； ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::NotIndexable { .. }));
}

#[test]
fn test_typecheck_if_body_var_not_visible_after_block() {
    let src = "もし 真 ならば ｛ 整数 Ｎ ＝ ５； ｝ 返す Ｎ；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredVariable(n, _) if n == "Ｎ"));
}

#[test]
fn test_typecheck_while_body_var_not_visible_after_block() {
    let src = "間 真 ならば ｛ 整数 Ｎ ＝ ５； ｝ 返す Ｎ；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredVariable(n, _) if n == "Ｎ"));
}

#[test]
fn test_typecheck_for_range_var_not_visible_after_loop() {
    let src = "繰り返す カウンタ ＝ ０ から ５ ならば ｛ 印刷（カウンタ）； ｝返す カウンタ；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredVariable(n, _) if n == "カウンタ"));
}

#[test]
fn test_typecheck_for_each_var_not_visible_after_loop() {
    let src = "整数列 数字 ＝ 【１、２】；各 要素 ： 数字 ならば ｛ 印刷（要素）； ｝返す 要素；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredVariable(n, _) if n == "要素"));
}

#[test]
fn test_typecheck_outer_var_visible_inside_nested_block() {
    let src = "整数 外 ＝ １０；もし 真 ならば ｛ 間 真 ならば ｛ 印刷（外）； ｝ ｝";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_shadowing_does_not_corrupt_outer_type() {
    // Outer 値 is Int; inner block shadows it with String, then exits.
    // After the block, 値 should still be Int, so adding it to an Int works.
    let src = "整数 値 ＝ １；もし 真 ならば ｛ 文字列 値 ＝ 「あ」； ｝ 整数 結果 ＝ 値 ＋ ２；";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_function_body_isolated_from_outer_scope() {
    // 外 is declared in the script scope, not as a param of 関数.
    // The function body must NOT see it.
    let src = "整数 外 ＝ １；関数 計算（整数 Ａ）ー＞ 整数 ｛ 返す 外； ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredVariable(n, _) if n == "外"));
}

#[test]
fn test_typecheck_if_then_and_else_have_separate_scopes() {
    let src = "もし 真 ならば ｛ 整数 Ａ ＝ １； ｝ 違えば ｛ 返す Ａ； ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredVariable(n, _) if n == "Ａ"));
}

#[test]
fn test_typecheck_try_catch_error_var_is_string() {
    let src = "試す ｛ 印刷（１）； ｝ 失敗 失敗内容 ｛ 印刷（失敗内容）； ｝";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_try_body_var_does_not_leak() {
    let src = "試す ｛ 整数 Ａ ＝ １； ｝ 失敗 失敗内容 ｛ 返す Ａ； ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredVariable(n, _) if n == "Ａ"));

    let src2 = "試す ｛ 整数 Ａ ＝ １； ｝ 失敗 失敗内容 ｛ 印刷（失敗内容）； ｝返す Ａ；";
    let ast2 = parse(src2);
    let err2 = TypeChecker::new().check(&ast2).unwrap_err();
    assert!(matches!(err2, TypeError::UndeclaredVariable(n, _) if n == "Ａ"));
}

#[test]
fn test_typecheck_try_catch_error_var_not_visible_after_block() {
    let src = "試す ｛ 印刷（１）； ｝ 失敗 失敗内容 ｛ 印刷（失敗内容）； ｝印刷（失敗内容）；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredVariable(n, _) if n == "失敗内容"));
}

#[test]
fn test_typecheck_try_body_type_error_still_rejected() {
    let src = "試す ｛ 整数 Ａ ＝ 「文字」； ｝ 失敗 失敗内容 ｛ ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::VarDeclMismatch { .. }));
}

// ── 10a: lambdas are lexically scoped (closures) ─────────────────────

#[test]
fn test_typecheck_lambda_may_reference_enclosing_variable() {
    // A lambda capturing an enclosing local is well-typed (unlike a named 関数,
    // whose body is isolated).
    let src = "整数 ｂ ＝ １０；関数＜（整数） ー＞ 整数＞ ｆ ＝ ｜ｎ：整数｜ ー＞ 整数 ｛ 返す ｎ ＋ ｂ； ｝；返す ｆ（５）；";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_named_function_body_still_isolated() {
    // A named 関数 must NOT see enclosing locals — closures are a lambda-only
    // feature; this guards against the lambda change leaking into 関数.
    let src =
        "整数 ｂ ＝ １０；関数 足す（整数 ｎ）ー＞ 整数 ｛ 返す ｎ ＋ ｂ； ｝返す 足す（５）；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredVariable(n, _) if n == "ｂ"));
}

#[test]
fn test_typecheck_lambda_capture_must_be_declared() {
    // Referencing a name that exists nowhere is still an error inside a lambda.
    let src = "関数＜（整数） ー＞ 整数＞ ｆ ＝ ｜ｎ：整数｜ ー＞ 整数 ｛ 返す ｎ ＋ 未定義； ｝；返す ｆ（５）；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredVariable(n, _) if n == "未定義"));
}

#[test]
fn test_typecheck_lambda_local_does_not_leak_to_enclosing_scope() {
    // A variable declared inside a lambda body is not visible after the lambda.
    let src =
        "関数＜（） ー＞ 整数＞ ｆ ＝ ｜｜ ー＞ 整数 ｛ 整数 内 ＝ １； 返す 内； ｝；返す 内；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::UndeclaredVariable(n, _) if n == "内"));
}

// ── 27d: 定数 (top-level constants) ─────────────────────────────────────────

#[test]
fn test_typecheck_const_visible_inside_function_body() {
    // Unlike a plain top-level local, a 定数 punches through the isolated
    // function-body scope.
    let src = "定数 整数 上限 ＝ １００；関数 倍（）ー＞ 整数 ｛ 返す 上限 ＊ ２； ｝";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_const_forward_reference_from_earlier_function() {
    // Functions are pre-registered before bodies are checked, so a function
    // declared before its 定数 can still reference it.
    let src = "関数 倍（）ー＞ 整数 ｛ 返す 上限 ＊ ２； ｝定数 整数 上限 ＝ １００；";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_const_reassignment_rejected() {
    let src = "定数 整数 上限 ＝ １００；上限 ＝ ５０；";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::AssignToConst { name, .. } if name == "上限"));
}

#[test]
fn test_typecheck_const_inside_function_body_rejected() {
    let src = "関数 主（）ー＞ 整数 ｛ 定数 整数 ｘ ＝ １； 返す ｘ； ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::ConstDeclNotAtTopLevel { name, .. } if name == "ｘ"));
}

#[test]
fn test_typecheck_const_inside_if_block_rejected() {
    let src = "もし 真 ならば ｛ 定数 整数 ｘ ＝ １； ｝";
    let ast = parse(src);
    let err = TypeChecker::new().check(&ast).unwrap_err();
    assert!(matches!(err, TypeError::ConstDeclNotAtTopLevel { name, .. } if name == "ｘ"));
}

#[test]
fn test_typecheck_local_param_shadows_const_of_same_name() {
    // A function parameter with the same name as a 定数 shadows it — the
    // parameter must be usable as an ordinary (reassignable) local.
    let src = "定数 整数 ｘ ＝ １；関数 更新（整数 ｘ）ー＞ 整数 ｛ ｘ ＝ ｘ ＋ １； 返す ｘ； ｝";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_index_assign_mutates_const_array_contents() {
    // Rebinding 上限 is rejected, but mutating the contents an array 定数
    // refers to is not — arrays have reference semantics.
    let src = "定数 整数列 リスト ＝ 【１、２】；関数 更新（）ー＞ 無 ｛ リスト【０】 ＝ ９； ｝";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}

#[test]
fn test_typecheck_match_on_const_subject() {
    let src = "構造 色 ｛ 赤（）、青（） ｝定数 色 現在 ＝ 赤（）；関数 説明（）ー＞ 文字列 ｛ 照合 現在 ｛ 赤（） ならば ｛ 返す 「赤」； ｝青（） ならば ｛ 返す 「青」； ｝ ｝ ｝";
    let ast = parse(src);
    assert!(TypeChecker::new().check(&ast).is_ok());
}
