use super::*;

#[test]
fn test_vm_supports_more_than_initial_locals() {
    // A script that declares more local slots than INITIAL_LOCALS must
    // grow the frame's slot vector on demand instead of panicking.
    let count = INITIAL_LOCALS + 50;
    let mut src = String::new();
    for i in 0..count {
        src.push_str(&format!("整数 ｖ{} ＝ ０；", i));
    }
    src.push_str(&format!("返す ｖ{}；", count - 1));
    assert_eq!(run(&src), Some(Value::Int(0)));
}

#[test]
fn test_vm_push_constant() {
    let constants = vec![Value::Int(42)];
    let instructions = vec![Instruction::LoadConst(0), Instruction::Return];
    let result = Vm::new(constants, instructions).run().unwrap();
    assert_eq!(result, Some(Value::Int(42)));
}

#[test]
fn test_vm_store_and_load_local() {
    let result = run("整数 年齢 ＝ ２０；返す 年齢；");
    assert_eq!(result, Some(Value::Int(20)));
}

#[test]
fn test_vm_addition() {
    let result = run("整数 結果 ＝ ３ ＋ ４；返す 結果；");
    assert_eq!(result, Some(Value::Int(7)));
}

#[test]
fn test_vm_operator_precedence() {
    let result = run("整数 結果 ＝ ２ ＋ ３ ＊ ４；返す 結果；");
    assert_eq!(result, Some(Value::Int(14)));
}

#[test]
fn test_vm_function_body_via_call() {
    // 関数 加算一（整数 Ａ）ー＞ 整数 ｛ 返す Ａ ＋ １； ｝
    // 返す 加算一（９）；  →  10
    let src = "関数 加算一（整数 Ａ）ー＞ 整数 ｛ 返す Ａ ＋ １； ｝返す 加算一（９）；";
    assert_eq!(run(src), Some(Value::Int(10)));
}

#[test]
fn test_vm_call_function() {
    // 関数 二倍（整数 Ａ）ー＞ 整数 ｛ 返す Ａ ＊ ２； ｝
    // 返す 二倍（５）；  →  10
    let src = "関数 二倍（整数 Ａ）ー＞ 整数 ｛ 返す Ａ ＊ ２； ｝返す 二倍（５）；";
    assert_eq!(run(src), Some(Value::Int(10)));
}

#[test]
fn test_vm_print_integer() {
    // 印刷（４２）；  — should not panic and produces no return value
    let result = run("印刷（４２）；");
    assert_eq!(result, None);
}

#[test]
fn test_vm_print_variable() {
    // 整数 Ａ ＝ ７；  印刷（Ａ）；
    let result = run("整数 Ａ ＝ ７；印刷（Ａ）；");
    assert_eq!(result, None);
}

#[test]
fn test_vm_print_then_return() {
    // 印刷（１）；  返す ２；  — prints 1, returns 2
    let result = run("印刷（１）；返す ２；");
    assert_eq!(result, Some(Value::Int(2)));
}

#[test]
fn test_vm_bool_literal_as_if_condition() {
    // 真偽 フラグ ＝ 真；もし フラグ ならば ｛ 返す １； ｝ 違えば ｛ 返す ０； ｝
    let result =
        run("真偽 フラグ ＝ 真；もし フラグ ならば ｛ 返す １； ｝ 違えば ｛ 返す ０； ｝");
    assert_eq!(result, Some(Value::Int(1)));
}

#[test]
fn test_vm_if_true_branch() {
    // もし １ ＝＝ １ ならば ｛ 返す １０； ｝
    // Condition is true → returns 10
    let result = run("もし １ ＝＝ １ ならば ｛ 返す １０； ｝");
    assert_eq!(result, Some(Value::Int(10)));
}

#[test]
fn test_vm_if_false_branch_skipped() {
    // もし １ ＝＝ ２ ならば ｛ 返す １０； ｝ 返す ０；
    // Condition is false → skips then_body, returns 0
    let result = run("もし １ ＝＝ ２ ならば ｛ 返す １０； ｝返す ０；");
    assert_eq!(result, Some(Value::Int(0)));
}

#[test]
fn test_vm_if_else() {
    // もし １ ＝＝ ２ ならば ｛ 返す １； ｝ 違えば ｛ 返す ２； ｝
    // Condition false → else branch → returns 2
    let result = run("もし １ ＝＝ ２ ならば ｛ 返す １； ｝ 違えば ｛ 返す ２； ｝");
    assert_eq!(result, Some(Value::Int(2)));
}

#[test]
fn test_vm_comparison_lt_gt() {
    // 整数 Ａ ＝ ３；  もし Ａ ＜ ５ ならば ｛ 返す １； ｝ 違えば ｛ 返す ０； ｝
    let result = run("整数 Ａ ＝ ３；もし Ａ ＜ ５ ならば ｛ 返す １； ｝ 違えば ｛ 返す ０； ｝");
    assert_eq!(result, Some(Value::Int(1)));
}

#[test]
fn test_vm_call_with_expression_arg() {
    // 関数 二倍（整数 Ａ）ー＞ 整数 ｛ 返す Ａ ＊ ２； ｝
    // 返す 二倍（３ ＋ ４）；  →  14
    let src = "関数 二倍（整数 Ａ）ー＞ 整数 ｛ 返す Ａ ＊ ２； ｝返す 二倍（３ ＋ ４）；";
    assert_eq!(run(src), Some(Value::Int(14)));
}

#[test]
fn test_vm_division_by_zero_returns_error() {
    // 整数 結果 ＝ １ ／ ０；
    let ast = Parser::new(Lexer::new("整数 結果 ＝ １ ／ ０；").tokenize())
        .parse()
        .unwrap();
    let mut compiler = Compiler::new();
    let script = compiler.compile(&ast).unwrap();
    let result = Vm::with_chunks(compiler.constants, compiler.chunks, script).run();
    assert_eq!(result, Err(RuntimeError::DivisionByZero));
}

#[test]
fn test_vm_float_division_by_zero_returns_error() {
    let ast = Parser::new(Lexer::new("小数 結果 ＝ １．０ ／ ０．０；").tokenize())
        .parse()
        .unwrap();
    let mut compiler = Compiler::new();
    let script = compiler.compile(&ast).unwrap();
    let result = Vm::with_chunks(compiler.constants, compiler.chunks, script).run();
    assert_eq!(result, Err(RuntimeError::DivisionByZero));
}

#[test]
fn test_vm_reassignment() {
    // 整数 年齢 ＝ ２０；年齢 ＝ ３０；返す 年齢；
    let result = run("整数 年齢 ＝ ２０；年齢 ＝ ３０；返す 年齢；");
    assert_eq!(result, Some(Value::Int(30)));
}

#[test]
fn test_vm_multi_param_call() {
    // 関数 加算（整数 Ａ、整数 Ｂ）ー＞ 整数 ｛ 返す Ａ ＋ Ｂ； ｝
    // 返す 加算（３、４）；  →  7
    let src = "関数 加算（整数 Ａ、整数 Ｂ）ー＞ 整数 ｛ 返す Ａ ＋ Ｂ； ｝返す 加算（３、４）；";
    assert_eq!(run(src), Some(Value::Int(7)));
}

#[test]
fn test_vm_unary_minus() {
    let result = run("整数 結果 ＝ ー５；返す 結果；");
    assert_eq!(result, Some(Value::Int(-5)));
}

#[test]
fn test_vm_unary_minus_in_expression() {
    let result = run("整数 結果 ＝ １０ ＋ ー３；返す 結果；");
    assert_eq!(result, Some(Value::Int(7)));
}

#[test]
fn test_vm_logical_and() {
    assert_eq!(run("返す 真 かつ 偽；"), Some(Value::Bool(false)));
    assert_eq!(run("返す 真 かつ 真；"), Some(Value::Bool(true)));
}

#[test]
fn test_vm_logical_or() {
    assert_eq!(run("返す 真 または 偽；"), Some(Value::Bool(true)));
    assert_eq!(run("返す 偽 または 偽；"), Some(Value::Bool(false)));
}

#[test]
fn test_vm_logical_not() {
    assert_eq!(run("返す 否定 真；"), Some(Value::Bool(false)));
    assert_eq!(run("返す 否定 偽；"), Some(Value::Bool(true)));
}

#[test]
fn test_vm_additional_comparison_operators() {
    assert_eq!(run("返す ３ ≦ ３；"), Some(Value::Bool(true)));
    assert_eq!(run("返す ５ ≧ １０；"), Some(Value::Bool(false)));
    assert_eq!(run("返す １ ≠ ２；"), Some(Value::Bool(true)));
}

#[test]
fn test_vm_string_concatenation() {
    let result = run("文字列 結果 ＝ 「あ」 ＋ 「い」；返す 結果；");
    assert_eq!(result, Some(Value::Str("あい".to_string())));
}

#[test]
fn test_vm_builtin_strlen() {
    let result = run("返す 文字数（「こんにちは」）；");
    assert_eq!(result, Some(Value::Int(5)));
}

#[test]
fn test_vm_builtin_parse_int() {
    let result = run("返す 整数化（「４２」）；");
    assert_eq!(result, Some(Value::Int(42)));
}

#[test]
fn test_vm_builtin_parse_float() {
    let result = run("返す 小数化（「３．５」）；");
    assert_eq!(result, Some(Value::Float(3.5)));
}

#[test]
fn test_vm_builtin_to_str_int() {
    let result = run("返す 文字列化（４２）；");
    assert_eq!(result, Some(Value::Str("42".to_string())));
}

#[test]
fn test_vm_builtin_to_str_float() {
    let result = run("返す 文字列化（３．５）；");
    assert_eq!(result, Some(Value::Str("3.5".to_string())));
}

#[test]
fn test_vm_builtin_to_str_bool() {
    let result = run("返す 文字列化（真）；");
    assert_eq!(result, Some(Value::Str("真".to_string())));
}

// ── 27c: 文字列化 over composite values (matches display_value/印刷) ──────────

#[test]
fn test_vm_builtin_to_str_array() {
    let result = run("返す 文字列化（【１、２】）；");
    assert_eq!(result, Some(Value::Str("【1、2】".to_string())));
}

#[test]
fn test_vm_builtin_to_str_record() {
    let src = "型 点 ｛ 整数 ｘ； ｝点 ｐ ＝ 点 ｛ ｘ：１ ｝；返す 文字列化（ｐ）；";
    let result = run(src);
    // Field names are stored as the raw (fullwidth) identifier text the
    // lexer read from source — ｘ (U+FF58), not ASCII x.
    assert_eq!(result, Some(Value::Str("｛ｘ：1｝".to_string())));
}

#[test]
fn test_vm_builtin_to_str_map() {
    let src =
        "取り込む 「辞書」；辞書＜文字列、整数＞ ｍ ＝ ｛「ｋ」：４２｝；返す 文字列化（ｍ）；";
    let result = run(src);
    assert_eq!(result, Some(Value::Str("｛「ｋ」：42｝".to_string())));
}

#[test]
fn test_vm_builtin_to_str_enum_no_payload() {
    let src = "構造 信号 ｛ 赤、 青 ｝信号 値 ＝ 赤（）；返す 文字列化（値）；";
    let result = run(src);
    assert_eq!(result, Some(Value::Str("赤".to_string())));
}

#[test]
fn test_vm_builtin_to_str_enum_with_payload() {
    let src = "構造 結果 ｛ 成功（整数） ｝結果 値 ＝ 成功（１）；返す 文字列化（値）；";
    let result = run(src);
    assert_eq!(result, Some(Value::Str("成功（1）".to_string())));
}

#[test]
fn test_vm_builtin_to_str_concat_motivating_case() {
    // The motivating use case from roadmap 27c: build a formatted string
    // containing a composite value via string concatenation.
    let src = "取り込む 「配列」；整数列 ａ ＝ 【１、２、３】；返す 「配列：」 ＋ 文字列化（ａ）；";
    let result = run(src);
    assert_eq!(result, Some(Value::Str("配列：【1、2、3】".to_string())));
}

#[test]
fn test_vm_builtin_parse_int_invalid_returns_error() {
    let ast = Parser::new(Lexer::new("返す 整数化（「abc」）；").tokenize())
        .parse()
        .unwrap();
    let mut compiler = Compiler::new();
    let script = compiler.compile(&ast).unwrap();
    let result = Vm::with_chunks(compiler.constants, compiler.chunks, script).run();
    assert!(matches!(result, Err(RuntimeError::InvalidConversion(_))));
}

#[test]
fn test_vm_builtin_int_to_float() {
    // No 取り込む needed — 小数値 is ungated, like 整数化/小数化/文字列化.
    let result = run("返す 小数値（３）；");
    assert_eq!(result, Some(Value::Float(3.0)));
}

#[test]
fn test_vm_builtin_float_to_int_truncates_toward_zero() {
    // Truncation, not floor/ceil/round: 3.9 → 3, not 4.
    let result = run("返す 整数値（３．９）；");
    assert_eq!(result, Some(Value::Int(3)));

    // Truncate toward zero (not floor): -3.9 → -3, not -4.
    let result = run("返す 整数値（ー３．９）；");
    assert_eq!(result, Some(Value::Int(-3)));
}

#[test]
fn test_vm_builtin_float_to_int_overflow_returns_error() {
    // 10.0^400 overflows f64 to infinity, which float_to_int rejects as
    // out-of-range for 整数 rather than panicking.
    let ast = Parser::new(
        Lexer::new("取り込む 「数学」；返す 整数値（累乗（１０．０、４００．０））；").tokenize(),
    )
    .parse()
    .unwrap();
    let mut compiler = Compiler::new();
    let script = compiler.compile(&ast).unwrap();
    let result = Vm::with_chunks(compiler.constants, compiler.chunks, script).run();
    assert!(matches!(result, Err(RuntimeError::InvalidConversion(_))));
}

#[test]
fn test_vm_uninitialized_local_returns_error() {
    // A hand-built program that reads local slot 0 without ever storing
    // into it first; this can't be produced by the compiler from valid
    // Hikari source (every declared variable is stored immediately), so
    // the instruction stream is constructed directly to exercise the
    // VM's own guard against reading an uninitialized local.
    let instructions = vec![Instruction::LoadLocal(0), Instruction::Return];
    let result = Vm::new(vec![], instructions).run();
    assert_eq!(result, Err(RuntimeError::UninitializedLocal(0)));
}

// ── 14b: 小数 whole numbers display with decimal point ───────────────

#[test]
fn test_vm_float_display_integral_value_shows_decimal_point() {
    // 1.0 must print as "1.0", not "1", to distinguish it from the integer 1.
    assert_eq!(
        run("取り込む 「文字列」；返す 文字列化（１．０）；"),
        Some(Value::Str("1.0".to_string()))
    );
}

#[test]
fn test_vm_float_display_fractional_value_unchanged() {
    assert_eq!(
        run("取り込む 「文字列」；返す 文字列化（１．５）；"),
        Some(Value::Str("1.5".to_string()))
    );
}

#[test]
fn test_vm_float_display_negative_integral_value_shows_decimal_point() {
    assert_eq!(
        run("取り込む 「文字列」；返す 文字列化（ー２．０）；"),
        Some(Value::Str("-2.0".to_string()))
    );
}

// ── 21b: i64::MIN literal ─────────────────────────────────────────────────────

#[test]
fn test_vm_i64_min_literal() {
    assert_eq!(
        run("返す ー９２２３３７２０３６８５４７７５８０８；"),
        Some(Value::Int(i64::MIN))
    );
}

#[test]
fn test_vm_i64_min_arithmetic() {
    // Adding 1 to i64::MIN overflows — must raise IntegerOverflow, not panic.
    let result =
        run_result("整数 ｘ ＝ ー９２２３３７２０３６８５４７７５８０８；返す ｘ ＋ ー１；");
    assert!(
        result.is_err(),
        "expected overflow error, got: {:?}",
        result
    );
}

// ── 21c: empty array literal inference ───────────────────────────────────────

#[test]
fn test_vm_empty_array_decl_and_append() {
    // 【】 initializes an empty array; 追加 adds elements; 要素数 reads length.
    assert_eq!(
        run("取り込む 「配列」；整数列 ａ ＝ 【】；追加（ａ、 ４２）；返す 要素数（ａ）；"),
        Some(Value::Int(1))
    );
}

// ── 22a: 結果＜T、E＞ type + ？ operator ─────────────────────────────────────

#[test]
fn test_vm_result_success_constructor_and_match() {
    let src = "結果＜整数、文字列＞ ｒ ＝ 成功（７）；\
               照合 ｒ ｛\
                 成功（ｎ） ならば ｛ 返す ｎ； ｝\
                 失敗（ｅ） ならば ｛ 返す ０； ｝\
               ｝";
    assert_eq!(run(src), Some(Value::Int(7)));
}

#[test]
fn test_vm_result_failure_constructor_and_match() {
    let src = "結果＜整数、文字列＞ ｒ ＝ 失敗（「エラー」）；\
               照合 ｒ ｛\
                 成功（ｎ） ならば ｛ 返す ｎ； ｝\
                 失敗（ｅ） ならば ｛ 返す ー１； ｝\
               ｝";
    assert_eq!(run(src), Some(Value::Int(-1)));
}

#[test]
fn test_vm_question_operator_success_unwraps() {
    // 割る returns 成功(5), ？ unwraps to 5
    let src = "関数 割る（整数 Ａ、整数 Ｂ）ー＞ 結果＜整数、文字列＞ ｛\
                 もし Ｂ ＝＝ ０ ならば ｛ 返す 失敗（「ゼロ除算」）； ｝\
                 返す 成功（Ａ ／ Ｂ）；\
               ｝\
               関数 計算（）ー＞ 結果＜整数、文字列＞ ｛\
                 整数 ｖ ＝ 割る（１０、２）？；\
                 返す 成功（ｖ）；\
               ｝\
               照合 計算（） ｛\
                 成功（ｎ） ならば ｛ 返す ｎ； ｝\
                 失敗（ｅ） ならば ｛ 返す ー１； ｝\
               ｝";
    assert_eq!(run(src), Some(Value::Int(5)));
}

#[test]
fn test_vm_question_operator_propagates_failure() {
    // 割る returns 失敗 when B==0; ？ propagates it up through 計算
    let src = "関数 割る（整数 Ａ、整数 Ｂ）ー＞ 結果＜整数、文字列＞ ｛\
                 もし Ｂ ＝＝ ０ ならば ｛ 返す 失敗（「ゼロ除算」）； ｝\
                 返す 成功（Ａ ／ Ｂ）；\
               ｝\
               関数 計算（）ー＞ 結果＜整数、文字列＞ ｛\
                 整数 ｖ ＝ 割る（１０、０）？；\
                 返す 成功（ｖ）；\
               ｝\
               照合 計算（） ｛\
                 成功（ｎ） ならば ｛ 返す ｎ； ｝\
                 失敗（ｅ） ならば ｛ 返す ー１； ｝\
               ｝";
    assert_eq!(run(src), Some(Value::Int(-1)));
}

// ── 27d: 定数 (top-level constants) ─────────────────────────────────────────

#[test]
fn test_vm_const_readable_inside_function_body() {
    let src = "定数 整数 上限 ＝ １００；関数 倍（）ー＞ 整数 ｛ 返す 上限 ＊ ２； ｝返す 倍（）；";
    assert_eq!(run_typed(src), Some(Value::Int(200)));
}

#[test]
fn test_vm_const_forward_reference_from_earlier_function() {
    // The function is declared (and its chunk compiled) before the 定数 it
    // references appears in source; the global slot must still resolve.
    let src = "関数 倍（）ー＞ 整数 ｛ 返す 上限 ＊ ２； ｝定数 整数 上限 ＝ １０；返す 倍（）；";
    assert_eq!(run_typed(src), Some(Value::Int(20)));
}

#[test]
fn test_vm_const_index_assign_mutates_shared_array() {
    // Mutating the array a 定数 refers to must be visible both inside the
    // function that mutated it and from top-level code afterward (reference
    // semantics — the 定数 binding itself never changes, only its contents).
    let src = "定数 整数列 リスト ＝ 【１、２、３】；\
               関数 更新（）ー＞ 無 ｛ リスト【０】 ＝ ９９； ｝\
               更新（）；\
               返す リスト【０】；";
    assert_eq!(run_typed(src), Some(Value::Int(99)));
}

#[test]
fn test_vm_const_used_across_multiple_functions() {
    let src = "定数 整数 基準 ＝ ５；\
               関数 加算（整数 ｎ）ー＞ 整数 ｛ 返す ｎ ＋ 基準； ｝\
               関数 減算（整数 ｎ）ー＞ 整数 ｛ 返す ｎ ー 基準； ｝\
               返す 加算（１０） ＋ 減算（１０）；";
    assert_eq!(run_typed(src), Some(Value::Int(20)));
}

#[test]
fn test_vm_const_match_subject() {
    let src = "構造 色 ｛ 赤（）、青（） ｝\
               定数 色 現在 ＝ 赤（）；\
               関数 説明（）ー＞ 整数 ｛\
                 照合 現在 ｛\
                   赤（） ならば ｛ 返す １； ｝\
                   青（） ならば ｛ 返す ２； ｝\
                 ｝\
               ｝\
               返す 説明（）；";
    assert_eq!(run_typed(src), Some(Value::Int(1)));
}
