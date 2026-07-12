use std::cell::RefCell;
use std::rc::Rc;

use crate::compiler::{BuiltinFn, Value};

use super::error::RuntimeError;
use super::value_ops::{display_value, float_to_int, normalize_digits, sort_values};

static RANDOM_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn next_random_i64(min: i64, max: i64) -> i64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64;
    let counter = RANDOM_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut seed = nanos ^ counter;
    seed ^= seed << 13;
    seed ^= seed >> 7;
    seed ^= seed << 17;
    // Compute the span in i128 so a wide [min, max] range can't overflow i64.
    let span = (max as i128) - (min as i128) + 1;
    let offset = (seed as u128 % span as u128) as i64;
    min + offset
}

// Integer ops use checked arithmetic so an overflow surfaces as a catchable
// RuntimeError instead of panicking the interpreter.

pub(super) fn call_builtin(
    builtin: BuiltinFn,
    args: &mut Vec<Value>,
) -> Result<Value, RuntimeError> {
    match builtin {
        BuiltinFn::Len => match args.pop() {
            Some(Value::Str(s)) => Ok(Value::Int(s.chars().count() as i64)),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Input => {
            let mut line = String::new();
            std::io::stdin()
                .read_line(&mut line)
                .map_err(|e| RuntimeError::InvalidConversion(e.to_string()))?;
            let trimmed = line.trim_end_matches(['\n', '\r']);
            Ok(Value::Str(trimmed.to_string()))
        }
        BuiltinFn::ParseInt => match args.pop() {
            Some(Value::Str(s)) => {
                normalize_digits(&s)
                    .parse::<i64>()
                    .map(Value::Int)
                    .map_err(|_| {
                        RuntimeError::InvalidConversion(format!(
                            "「{}」は整数に変換できません。",
                            s
                        ))
                    })
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::ParseFloat => match args.pop() {
            Some(Value::Str(s)) => normalize_digits(&s)
                .parse::<f64>()
                .map(Value::Float)
                .map_err(|_| {
                    RuntimeError::InvalidConversion(format!("「{}」は小数に変換できません。", s))
                }),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::ToStr => match args.pop() {
            Some(val) => Ok(Value::Str(display_value(&val))),
            None => Err(RuntimeError::StackUnderflow),
        },
        BuiltinFn::Abs => match args.pop() {
            Some(Value::Int(n)) => n
                .checked_abs()
                .map(Value::Int)
                .ok_or(RuntimeError::IntegerOverflow),
            Some(Value::Float(f)) => Ok(Value::Float(f.abs())),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Sqrt => match args.pop() {
            Some(Value::Int(n)) => {
                if n < 0 {
                    Err(RuntimeError::InvalidConversion(
                        "負の数の平方根は計算できません。".to_string(),
                    ))
                } else {
                    Ok(Value::Float((n as f64).sqrt()))
                }
            }
            Some(Value::Float(f)) => {
                if f < 0.0 {
                    Err(RuntimeError::InvalidConversion(
                        "負の数の平方根は計算できません。".to_string(),
                    ))
                } else {
                    Ok(Value::Float(f.sqrt()))
                }
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Random => {
            let (min, max) = match (args.first().cloned(), args.get(1).cloned()) {
                (Some(Value::Int(min)), Some(Value::Int(max))) => (min, max),
                _ => return Err(RuntimeError::TypeMismatch),
            };
            if min > max {
                return Err(RuntimeError::InvalidConversion(
                    "乱数の範囲が無効です（最小値が最大値より大きいです）。".to_string(),
                ));
            }
            Ok(Value::Int(next_random_i64(min, max)))
        }
        BuiltinFn::Max => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Int(a)), Some(Value::Int(b))) => Ok(Value::Int(a.max(b))),
            (Some(Value::Float(a)), Some(Value::Float(b))) => Ok(Value::Float(a.max(b))),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Min => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Int(a)), Some(Value::Int(b))) => Ok(Value::Int(a.min(b))),
            (Some(Value::Float(a)), Some(Value::Float(b))) => Ok(Value::Float(a.min(b))),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Split => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Str(s)), Some(Value::Str(sep))) => {
                let parts: Vec<Value> = s
                    .split(sep.as_str())
                    .map(|p| Value::Str(p.to_string()))
                    .collect();
                Ok(Value::Array(Rc::new(RefCell::new(parts))))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Join => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Array(arr)), Some(Value::Str(sep))) => {
                let joined = arr
                    .borrow()
                    .iter()
                    .map(display_value)
                    .collect::<Vec<_>>()
                    .join(&sep);
                Ok(Value::Str(joined))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Contains => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Str(s)), Some(Value::Str(needle))) => Ok(Value::Bool(s.contains(&needle))),
            (Some(Value::Map(m)), Some(Value::Str(key))) => {
                Ok(Value::Bool(m.borrow().contains_key(&key)))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Replace => {
            match (
                args.first().cloned(),
                args.get(1).cloned(),
                args.get(2).cloned(),
            ) {
                (Some(Value::Str(s)), Some(Value::Str(old)), Some(Value::Str(new))) => {
                    Ok(Value::Str(s.replace(&old, &new)))
                }
                _ => Err(RuntimeError::TypeMismatch),
            }
        }
        BuiltinFn::Pow => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Int(base)), Some(Value::Int(exp))) => {
                // Negative exponents have no integer result; checked_pow also
                // needs a u32, so both bounds are validated up front.
                let exp_u32 = u32::try_from(exp).map_err(|_| {
                    RuntimeError::InvalidConversion(
                        "整数の累乗では指数は０以上である必要があります。".to_string(),
                    )
                })?;
                base.checked_pow(exp_u32)
                    .map(Value::Int)
                    .ok_or(RuntimeError::IntegerOverflow)
            }
            (Some(Value::Float(base)), Some(Value::Float(exp))) => Ok(Value::Float(base.powf(exp))),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Floor => match args.pop() {
            Some(Value::Float(f)) => float_to_int(f.floor()),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Ceil => match args.pop() {
            Some(Value::Float(f)) => float_to_int(f.ceil()),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Round => match args.pop() {
            Some(Value::Float(f)) => float_to_int(f.round()),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Rem => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Int(_)), Some(Value::Int(0))) => Err(RuntimeError::DivisionByZero),
            // checked_rem matches the VM's ％ operator: it also guards
            // i64::MIN % -1, which would otherwise overflow and panic.
            (Some(Value::Int(a)), Some(Value::Int(b))) => a
                .checked_rem(b)
                .map(Value::Int)
                .ok_or(RuntimeError::IntegerOverflow),
            (Some(Value::Float(a)), Some(Value::Float(b))) => Ok(Value::Float(a % b)),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::ArrayLen => match args.pop() {
            Some(Value::Array(a)) => Ok(Value::Int(a.borrow().len() as i64)),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Push => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Array(a)), Some(val)) => {
                a.borrow_mut().push(val);
                // 追加 is 無-typed; there's no Value::Void, so CallBuiltin
                // (which always pushes one result) gets a placeholder that's
                // never observed since the typechecker forbids using a 無
                // call's result as a value.
                Ok(Value::Int(0))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Pop => match args.pop() {
            Some(Value::Array(a)) => a.borrow_mut().pop().ok_or(RuntimeError::EmptyArray),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::ArrayContains => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Array(a)), Some(val)) => Ok(Value::Bool(a.borrow().contains(&val))),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::IndexOf => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Array(a)), Some(val)) => {
                let pos = a.borrow().iter().position(|v| v == &val);
                Ok(Value::Int(pos.map(|p| p as i64).unwrap_or(-1)))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Reverse => match args.pop() {
            Some(Value::Array(a)) => {
                a.borrow_mut().reverse();
                Ok(Value::Array(a))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Sort => match args.pop() {
            Some(Value::Array(a)) => {
                {
                    let mut borrowed = a.borrow_mut();
                    sort_values(&mut borrowed)?;
                }
                Ok(Value::Array(a))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        // Unlike the other array builtins, 部分列 returns a NEW array rather
        // than mutating the original — slicing-as-copy matches the common
        // convention in other languages, even though 逆順/整列/追加/取り出す
        // here all mutate in place.
        BuiltinFn::Slice => {
            match (
                args.first().cloned(),
                args.get(1).cloned(),
                args.get(2).cloned(),
            ) {
                (Some(Value::Array(a)), Some(Value::Int(start)), Some(Value::Int(end))) => {
                    let borrowed = a.borrow();
                    let len = borrowed.len();
                    if start < 0 || end < 0 || start > end || end as usize > len {
                        return Err(RuntimeError::IndexOutOfBounds {
                            index: if start < 0 || start as usize > len {
                                start
                            } else {
                                end
                            },
                            len,
                        });
                    }
                    let slice = borrowed[start as usize..end as usize].to_vec();
                    Ok(Value::Array(Rc::new(RefCell::new(slice))))
                }
                _ => Err(RuntimeError::TypeMismatch),
            }
        }
        BuiltinFn::MapKeys => match args.pop() {
            Some(Value::Map(m)) => {
                let borrowed = m.borrow();
                let mut keys: Vec<Value> = borrowed.keys().map(|k| Value::Str(k.clone())).collect();
                // Sort for deterministic ordering.
                keys.sort_by(|a, b| match (a, b) {
                    (Value::Str(x), Value::Str(y)) => x.cmp(y),
                    _ => unreachable!("MapKeys sort: map keys are always strings"),
                });
                Ok(Value::Array(Rc::new(RefCell::new(keys))))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::MapValues => match args.pop() {
            Some(Value::Map(m)) => {
                let borrowed = m.borrow();
                // Sort by key for deterministic ordering.
                let mut entries: Vec<(&String, &Value)> = borrowed.iter().collect();
                entries.sort_by_key(|(k, _)| k.as_str());
                let vals: Vec<Value> = entries.into_iter().map(|(_, v)| v.clone()).collect();
                Ok(Value::Array(Rc::new(RefCell::new(vals))))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::MapDelete => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Map(m)), Some(Value::Str(key))) => {
                m.borrow_mut().remove(&key);
                // 削除 is 無-typed; return a placeholder like Push does.
                Ok(Value::Int(0))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::ReadFile => match args.pop() {
            Some(Value::Str(path)) => std::fs::read_to_string(&path)
                .map(Value::Str)
                .map_err(|e| RuntimeError::IoError(format!("「{}」を読み込めません: {}", path, e))),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::WriteFile => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Str(path)), Some(Value::Str(contents))) => {
                std::fs::write(&path, contents).map_err(|e| {
                    RuntimeError::IoError(format!("「{}」に書き込めません: {}", path, e))
                })?;
                // ファイル書く is 無-typed; return a placeholder like Push does.
                Ok(Value::Int(0))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::PrintNoNewline => match args.pop() {
            Some(val) => {
                use std::io::Write;
                print!("{}", display_value(&val));
                // Flush so output ordering is correct when not newline-terminated.
                let _ = std::io::stdout().flush();
                // 表示 is 無-typed; return a placeholder like Push does.
                Ok(Value::Int(0))
            }
            None => Err(RuntimeError::StackUnderflow),
        },
        BuiltinFn::EnvVar => match args.pop() {
            // A missing (or non-UTF-8) variable reads as the empty string,
            // sparing user code an option type for the common lookup case.
            Some(Value::Str(name)) => Ok(Value::Str(std::env::var(&name).unwrap_or_default())),
            _ => Err(RuntimeError::TypeMismatch),
        },
        // These builtins are handled directly in step(): the HOFs need the
        // frame machinery, and 引数 needs the VM's stored program arguments.
        // They never reach call_builtin.
        BuiltinFn::MapArray
        | BuiltinFn::FilterArray
        | BuiltinFn::FoldArray
        | BuiltinFn::ProgramArgs => {
            unreachable!("handled in step()")
        }

        // ── Phase 15: safe access returning 省略可 ─────────────────────────
        BuiltinFn::SafeGet => {
            // 取得(辞書＜K,V＞, K) → 省略可＜V＞
            // 取得(T列, 整数) → 省略可＜T＞
            let key = args.pop().ok_or(RuntimeError::StackUnderflow)?;
            let coll = args.pop().ok_or(RuntimeError::StackUnderflow)?;
            let some = |v: Value| Value::Enum {
                enum_name: "省略可".to_string(),
                variant: "有る".to_string(),
                payload: vec![v],
            };
            let none = || Value::Enum {
                enum_name: "省略可".to_string(),
                variant: "無し".to_string(),
                payload: vec![],
            };
            match (coll, key) {
                (Value::Map(m), Value::Str(k)) => {
                    let result = m.borrow().get(&k).cloned();
                    Ok(result.map(some).unwrap_or_else(none))
                }
                (Value::Array(a), Value::Int(i)) => {
                    let borrowed = a.borrow();
                    let result = if i >= 0 {
                        borrowed.get(i as usize).cloned()
                    } else {
                        None
                    };
                    Ok(result.map(some).unwrap_or_else(none))
                }
                _ => Err(RuntimeError::TypeMismatch),
            }
        }

        BuiltinFn::SafePos => {
            // 位置可(T列, T) → 省略可＜整数＞
            let val = args.pop().ok_or(RuntimeError::StackUnderflow)?;
            let arr = args.pop().ok_or(RuntimeError::StackUnderflow)?;
            match arr {
                Value::Array(a) => {
                    let pos = a.borrow().iter().position(|v| v == &val);
                    Ok(match pos {
                        Some(p) => Value::Enum {
                            enum_name: "省略可".to_string(),
                            variant: "有る".to_string(),
                            payload: vec![Value::Int(p as i64)],
                        },
                        None => Value::Enum {
                            enum_name: "省略可".to_string(),
                            variant: "無し".to_string(),
                            payload: vec![],
                        },
                    })
                }
                _ => Err(RuntimeError::TypeMismatch),
            }
        }

        // ── Phase 17a: richer strings ─────────────────────────────────────────
        BuiltinFn::ToUpperCase => match args.pop() {
            Some(Value::Str(s)) => Ok(Value::Str(s.to_uppercase())),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::ToLowerCase => match args.pop() {
            Some(Value::Str(s)) => Ok(Value::Str(s.to_lowercase())),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Trim => match args.pop() {
            Some(Value::Str(s)) => Ok(Value::Str(s.trim().to_string())),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::StartsWith => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Str(s)), Some(Value::Str(prefix))) => {
                Ok(Value::Bool(s.starts_with(prefix.as_str())))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::EndsWith => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Str(s)), Some(Value::Str(suffix))) => {
                Ok(Value::Bool(s.ends_with(suffix.as_str())))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Substring => {
            match (
                args.first().cloned(),
                args.get(1).cloned(),
                args.get(2).cloned(),
            ) {
                (Some(Value::Str(s)), Some(Value::Int(start)), Some(Value::Int(end))) => {
                    let chars: Vec<char> = s.chars().collect();
                    let len = chars.len() as i64;
                    let start = start.max(0).min(len) as usize;
                    let end = end.max(0).min(len) as usize;
                    let end = end.max(start);
                    Ok(Value::Str(chars[start..end].iter().collect()))
                }
                _ => Err(RuntimeError::TypeMismatch),
            }
        }
        BuiltinFn::StrFind => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Str(s)), Some(Value::Str(sub))) => {
                let result = s
                    .find(sub.as_str())
                    .map(|byte_pos| s[..byte_pos].chars().count() as i64);
                Ok(match result {
                    Some(p) => Value::Enum {
                        enum_name: "省略可".to_string(),
                        variant: "有る".to_string(),
                        payload: vec![Value::Int(p)],
                    },
                    None => Value::Enum {
                        enum_name: "省略可".to_string(),
                        variant: "無し".to_string(),
                        payload: vec![],
                    },
                })
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::RepeatStr => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Str(s)), Some(Value::Int(n))) => {
                let n = n.max(0) as usize;
                Ok(Value::Str(s.repeat(n)))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },

        // ── Phase 17b: more numerics ──────────────────────────────────────────
        BuiltinFn::Sign => match args.pop() {
            Some(Value::Int(n)) => Ok(Value::Int(n.signum())),
            Some(Value::Float(f)) => Ok(Value::Int(if f == 0.0 { 0 } else { f.signum() as i64 })),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Clamp => {
            match (
                args.first().cloned(),
                args.get(1).cloned(),
                args.get(2).cloned(),
            ) {
                (Some(Value::Int(v)), Some(Value::Int(lo)), Some(Value::Int(hi))) => {
                    Ok(Value::Int(v.max(lo).min(hi)))
                }
                (Some(Value::Float(v)), Some(Value::Float(lo)), Some(Value::Float(hi))) => {
                    Ok(Value::Float(v.max(lo).min(hi)))
                }
                _ => Err(RuntimeError::TypeMismatch),
            }
        }
        // 総和 over an 整数列. The compiler emits this only for integer arrays,
        // so an empty array correctly sums to the integer identity 0.
        BuiltinFn::Sum => match args.pop() {
            Some(Value::Array(arr)) => {
                let elems = arr.borrow();
                let mut sum = 0i64;
                for e in elems.iter() {
                    match e {
                        Value::Int(n) => {
                            sum = sum.checked_add(*n).ok_or(RuntimeError::IntegerOverflow)?;
                        }
                        _ => return Err(RuntimeError::TypeMismatch),
                    }
                }
                Ok(Value::Int(sum))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        // 総和 over a 小数列. Emitted by the compiler when the type checker knows
        // the element type is 小数, so an empty array yields the float identity
        // 0.0 — not the integer 0 the untyped path would otherwise produce.
        BuiltinFn::SumFloat => match args.pop() {
            Some(Value::Array(arr)) => {
                let mut sum = 0.0f64;
                for e in arr.borrow().iter() {
                    match e {
                        Value::Float(f) => sum += *f,
                        _ => return Err(RuntimeError::TypeMismatch),
                    }
                }
                Ok(Value::Float(sum))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Average => match args.pop() {
            Some(Value::Array(arr)) => {
                let elems = arr.borrow();
                if elems.is_empty() {
                    return Err(RuntimeError::DivisionByZero);
                }
                let n = elems.len() as f64;
                let sum: f64 = match &elems[0] {
                    Value::Int(_) => elems
                        .iter()
                        .map(|e| match e {
                            Value::Int(x) => *x as f64,
                            _ => 0.0,
                        })
                        .sum(),
                    Value::Float(_) => elems
                        .iter()
                        .map(|e| match e {
                            Value::Float(f) => *f,
                            _ => 0.0,
                        })
                        .sum(),
                    _ => return Err(RuntimeError::TypeMismatch),
                };
                Ok(Value::Float(sum / n))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::ArrayMax => match args.pop() {
            Some(Value::Array(arr)) => {
                let elems = arr.borrow();
                if elems.is_empty() {
                    return Err(RuntimeError::EmptyArray);
                }
                let max = elems[1..]
                    .iter()
                    .fold(elems[0].clone(), |a, b| match (&a, b) {
                        (Value::Int(x), Value::Int(y)) => {
                            if y > x {
                                b.clone()
                            } else {
                                a.clone()
                            }
                        }
                        (Value::Float(x), Value::Float(y)) => {
                            if y > x {
                                b.clone()
                            } else {
                                a.clone()
                            }
                        }
                        (Value::Str(x), Value::Str(y)) => {
                            if y > x {
                                b.clone()
                            } else {
                                a.clone()
                            }
                        }
                        _ => a.clone(),
                    });
                Ok(max)
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::ArrayMin => match args.pop() {
            Some(Value::Array(arr)) => {
                let elems = arr.borrow();
                if elems.is_empty() {
                    return Err(RuntimeError::EmptyArray);
                }
                let min = elems[1..]
                    .iter()
                    .fold(elems[0].clone(), |a, b| match (&a, b) {
                        (Value::Int(x), Value::Int(y)) => {
                            if y < x {
                                b.clone()
                            } else {
                                a.clone()
                            }
                        }
                        (Value::Float(x), Value::Float(y)) => {
                            if y < x {
                                b.clone()
                            } else {
                                a.clone()
                            }
                        }
                        (Value::Str(x), Value::Str(y)) => {
                            if y < x {
                                b.clone()
                            } else {
                                a.clone()
                            }
                        }
                        _ => a.clone(),
                    });
                Ok(min)
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Sin => match args.pop() {
            Some(Value::Float(f)) => Ok(Value::Float(f.sin())),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Cos => match args.pop() {
            Some(Value::Float(f)) => Ok(Value::Float(f.cos())),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Tan => match args.pop() {
            Some(Value::Float(f)) => Ok(Value::Float(f.tan())),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Ln => match args.pop() {
            Some(Value::Float(f)) => Ok(Value::Float(f.ln())),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Exp => match args.pop() {
            Some(Value::Float(f)) => Ok(Value::Float(f.exp())),
            _ => Err(RuntimeError::TypeMismatch),
        },

        // ── Phase 17c: more array ops ─────────────────────────────────────────
        BuiltinFn::Concat => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Array(a)), Some(Value::Array(b))) => {
                let mut result = a.borrow().clone();
                result.extend_from_slice(&b.borrow());
                Ok(Value::Array(Rc::new(RefCell::new(result))))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Flatten => match args.pop() {
            Some(Value::Array(outer)) => {
                let mut result = Vec::new();
                for item in outer.borrow().iter() {
                    match item {
                        Value::Array(inner) => result.extend_from_slice(&inner.borrow()),
                        _ => return Err(RuntimeError::TypeMismatch),
                    }
                }
                Ok(Value::Array(Rc::new(RefCell::new(result))))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        // HOF: handled in step() like MapArray/FilterArray/FoldArray.
        BuiltinFn::AnyArray | BuiltinFn::AllArray | BuiltinFn::CountArray => {
            unreachable!("handled in step()")
        }

        // ── Phase 17d: more map ops ───────────────────────────────────────────
        BuiltinFn::MapMerge => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Map(a)), Some(Value::Map(b))) => {
                let mut result = a.borrow().clone();
                for (k, v) in b.borrow().iter() {
                    result.insert(k.clone(), v.clone());
                }
                Ok(Value::Map(Rc::new(RefCell::new(result))))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::MapSize => match args.pop() {
            Some(Value::Map(m)) => Ok(Value::Int(m.borrow().len() as i64)),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::MapGetOrDefault => {
            match (
                args.first().cloned(),
                args.get(1).cloned(),
                args.get(2).cloned(),
            ) {
                (Some(Value::Map(m)), Some(Value::Str(key)), Some(default)) => {
                    Ok(m.borrow().get(&key).cloned().unwrap_or(default))
                }
                _ => Err(RuntimeError::TypeMismatch),
            }
        }

        // ── Phase 17e: time ───────────────────────────────────────────────────
        BuiltinFn::NowMillis => {
            let ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as i64;
            Ok(Value::Int(ms))
        }
        BuiltinFn::Elapsed => match args.pop() {
            Some(Value::Int(start)) => {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis() as i64;
                // saturating_sub avoids an overflow panic if a caller passes a
                // bogus (e.g. very negative) start timestamp; a real 現在時刻
                // start always yields a small non-negative elapsed value.
                Ok(Value::Int(now.saturating_sub(start)))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Sleep => match args.pop() {
            Some(Value::Int(ms)) => {
                if ms > 0 {
                    std::thread::sleep(std::time::Duration::from_millis(ms as u64));
                }
                Ok(Value::Int(0))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },

        // ── Phase 23b: more array ops ─────────────────────────────────────────
        BuiltinFn::Dedup => match args.pop() {
            Some(Value::Array(arr)) => {
                let mut seen: Vec<Value> = Vec::new();
                for v in arr.borrow().iter() {
                    if !seen.iter().any(|s| s == v) {
                        seen.push(v.clone());
                    }
                }
                Ok(Value::Array(std::rc::Rc::new(std::cell::RefCell::new(
                    seen,
                ))))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Chunk => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Array(arr)), Some(Value::Int(size))) => {
                if size <= 0 {
                    return Err(RuntimeError::IndexOutOfBounds {
                        index: size,
                        len: 0,
                    });
                }
                let size = size as usize;
                let chunks: Vec<Value> = arr
                    .borrow()
                    .chunks(size)
                    .map(|c| Value::Array(std::rc::Rc::new(std::cell::RefCell::new(c.to_vec()))))
                    .collect();
                Ok(Value::Array(std::rc::Rc::new(std::cell::RefCell::new(
                    chunks,
                ))))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        // FoldRight is a HOF — handled in the machine's step loop like MapArray/FoldArray.
        BuiltinFn::FoldRight => Err(RuntimeError::TypeMismatch),

        // ── Phase 23b: string ops ─────────────────────────────────────────────
        BuiltinFn::PadLeft => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Str(s)), Some(Value::Int(width))) => {
                let w = width.max(0) as usize;
                Ok(Value::Str(format!("{:<width$}", s, width = w)))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::PadRight => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Str(s)), Some(Value::Int(width))) => {
                let w = width.max(0) as usize;
                Ok(Value::Str(format!("{:>width$}", s, width = w)))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::FormatRadix => match (args.first().cloned(), args.get(1).cloned()) {
            (Some(Value::Int(n)), Some(Value::Int(radix))) => {
                if radix < 2 || radix > 36 {
                    return Err(RuntimeError::IndexOutOfBounds {
                        index: radix,
                        len: 0,
                    });
                }
                let radix = radix as u32;
                let result = if n < 0 {
                    let abs = (n as i128).unsigned_abs();
                    format!("-{}", radix_fmt(abs, radix))
                } else {
                    radix_fmt(n as u128, radix)
                };
                Ok(Value::Str(result))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },

        // ── Phase 23d: richer I/O ─────────────────────────────────────────────
        BuiltinFn::ReadAllInput => {
            use std::io::BufRead;
            let stdin = std::io::stdin();
            let lines: Vec<Value> = stdin
                .lock()
                .lines()
                .map(|l| Value::Str(l.unwrap_or_default()))
                .collect();
            Ok(Value::Array(std::rc::Rc::new(std::cell::RefCell::new(
                lines,
            ))))
        }
        BuiltinFn::PrintStderr => match args.pop() {
            Some(v) => {
                eprintln!("{}", crate::vm::value_ops::display_value(&v));
                Ok(Value::Int(0))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::PrintStderrNoNewline => match args.pop() {
            Some(v) => {
                use std::io::Write;
                eprint!("{}", crate::vm::value_ops::display_value(&v));
                std::io::stderr().flush().ok();
                Ok(Value::Int(0))
            }
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::Exit => match args.pop() {
            Some(Value::Int(code)) => {
                std::process::exit(code as i32);
            }
            _ => Err(RuntimeError::TypeMismatch),
        },

        // ── Phase 24b: assertions ─────────────────────────────────────────────
        BuiltinFn::Assert => match args.pop() {
            Some(Value::Bool(true)) => Ok(Value::Int(0)),
            Some(Value::Bool(false)) => Err(RuntimeError::AssertionFailed),
            _ => Err(RuntimeError::TypeMismatch),
        },

        // ── Phase 27a: numeric conversions ──────────────────────────────────────
        BuiltinFn::IntToFloat => match args.pop() {
            Some(Value::Int(n)) => Ok(Value::Float(n as f64)),
            _ => Err(RuntimeError::TypeMismatch),
        },
        BuiltinFn::FloatToInt => match args.pop() {
            Some(Value::Float(f)) => float_to_int(f),
            _ => Err(RuntimeError::TypeMismatch),
        },
    }
}

fn radix_fmt(mut n: u128, radix: u32) -> String {
    if n == 0 {
        return "0".to_string();
    }
    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut buf = Vec::new();
    while n > 0 {
        buf.push(DIGITS[(n % radix as u128) as usize] as char);
        n /= radix as u128;
    }
    buf.iter().rev().collect()
}
