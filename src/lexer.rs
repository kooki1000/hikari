#[derive(Debug, PartialEq, Clone)]
pub enum TokenKind {
    // Type keywords
    TyInt,         // 整数
    TyFloat,       // 小数
    TyString,      // 文字列
    TyBool,        // 真偽
    TyVoid,        // 無
    TyIntArray,    // 整数列
    TyFloatArray,  // 小数列
    TyStringArray, // 文字列列
    TyBoolArray,   // 真偽列

    // Statement keywords
    KwFn,       // 関数
    KwReturn,   // 返す
    KwPrint,    // 印刷
    KwIf,       // もし
    KwThen,     // ならば
    KwElse,     // 違えば
    KwWhile,    // 間
    KwAnd,      // かつ
    KwOr,       // または
    KwNot,      // 否定
    KwForRange, // 繰り返す
    KwFrom,     // から
    KwEach,     // 各
    KwTry,      // 試す
    KwCatch,    // 失敗
    KwImport,   // 取り込む
    KwNewArray, // 新配列
    KwBreak,    // 抜ける
    KwContinue, // 続ける
    KwType,     // 型
    KwEnum,     // 構造
    KwMatch,    // 照合
    KwMap,      // 辞書
    KwArray,    // 配列
    KwOption,   // 省略可
    KwAs,       // として  (aliased import: 取り込む 「…」 として エイリアス)
    KwPub,      // 公開    (export marker: 公開 関数 …)
    KwConst,    // 定数    (top-level read-only global: 定数 型 名前 ＝ 式；)

    Pipe,     // ｜ (U+FF5C full-width vertical bar) — lambda parameter delimiter
    Question, // ？ (U+FF1F full-width question mark) — postfix result-propagation

    // Literals
    LitInt(i64),
    // A positive integer magnitude that fits in u64 but not i64. The only value
    // that produces this today is 9223372036854775808 (= |i64::MIN|); it is only
    // valid directly after a negation operator (ー) where it folds to i64::MIN.
    LitIntLarge(u64),
    LitFloat(f64),
    LitString(String),
    LitTrue,  // 真
    LitFalse, // 偽

    // Operators & punctuation
    Assign,      // ＝
    EqEq,        // ＝＝
    Lt,          // ＜
    Gt,          // ＞
    LtEq,        // ≦
    GtEq,        // ≧
    NotEq,       // ≠
    Semi,        // ；
    Plus,        // ＋
    Minus,       // ー  (also prefix of arrow)
    Star,        // ＊
    Slash,       // ／
    Percent,     // ％
    LBrace,      // ｛
    RBrace,      // ｝
    LParen,      // （
    RParen,      // ）
    Comma,       // 、
    Arrow,       // ー＞
    LBracket,    // 【
    RBracket,    // 】
    Colon,       // ：
    DoubleColon, // ：： (record field access)

    // Identifier (user-defined name)
    Ident(String),

    // A lexeme that could not be tokenized (e.g. a malformed or overflowing
    // number literal). Carries the offending text so the parser can report it.
    Invalid(String),

    Eof,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    pub line: usize,
    pub col: usize,
    pub len: usize,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

/// A single-line comment captured as a side channel during lexing.
#[derive(Debug, Clone)]
pub struct Comment {
    /// Source line the comment starts on (1-based).
    pub line: usize,
    /// Column where `＃` appears (1-based). Reserved for future use (e.g.
    /// distinguishing own-line from trailing comments at the lexer level).
    #[allow(dead_code)]
    pub col: usize,
    /// Everything after the `＃` to end-of-line (may include a leading space).
    pub text: String,
}

pub struct Lexer {
    source: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
    /// Comments collected during tokenization; consumed by `into_comments`.
    comments: Vec<Comment>,
}

impl Lexer {
    pub fn new(src: &str) -> Self {
        Self {
            source: src.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
            comments: Vec::new(),
        }
    }

    /// Consume the lexer and return the comments collected during tokenization.
    pub fn into_comments(self) -> Vec<Comment> {
        self.comments
    }

    fn peek(&self) -> Option<char> {
        self.source.get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.source.get(self.pos).copied();
        self.pos += 1;
        if let Some(c) = ch {
            if c == '\n' {
                self.line += 1;
                self.col = 1;
            } else {
                self.col += 1;
            }
        }
        ch
    }

    fn skip_whitespace(&mut self) {
        loop {
            while self.peek().map(|c| c.is_whitespace()).unwrap_or(false) {
                self.advance();
            }
            if self.peek() == Some('＃') {
                let comment_line = self.line;
                let comment_col = self.col;
                self.advance(); // consume ＃
                let mut text = String::new();
                while let Some(c) = self.peek() {
                    if c == '\n' {
                        break;
                    }
                    text.push(c);
                    self.advance();
                }
                self.comments.push(Comment {
                    line: comment_line,
                    col: comment_col,
                    text,
                });
            } else {
                break;
            }
        }
    }

    fn read_word(&mut self) -> String {
        let mut word = String::new();
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() || is_symbol(ch) {
                break;
            }
            word.push(ch);
            self.advance();
        }
        word
    }

    fn read_string_literal(&mut self) -> String {
        // Opening 「 already consumed; read until 」.
        let mut s = String::new();
        while let Some(ch) = self.advance() {
            if ch == '」' {
                break;
            }
            s.push(ch);
        }
        s
    }

    fn read_number(&mut self, first: char) -> TokenKind {
        let mut s = String::new();
        s.push(fw_digit_to_ascii(first));
        let mut is_float = false;
        while let Some(ch) = self.peek() {
            if is_fullwidth_digit(ch) {
                s.push(fw_digit_to_ascii(ch));
                self.advance();
            } else if ch == '．' {
                is_float = true;
                s.push('.');
                self.advance();
            } else {
                break;
            }
        }
        if is_float {
            match s.parse() {
                Ok(f) => TokenKind::LitFloat(f),
                Err(_) => TokenKind::Invalid(s),
            }
        } else {
            match s.parse::<u64>() {
                Ok(n) if n <= i64::MAX as u64 => TokenKind::LitInt(n as i64),
                // |i64::MIN| = 9223372036854775808 fits in u64 but not i64.
                // Valid only when negated; the parser folds ー + LitIntLarge into i64::MIN.
                Ok(n) if n == i64::MAX as u64 + 1 => TokenKind::LitIntLarge(n),
                _ => TokenKind::Invalid(s),
            }
        }
    }

    fn keyword_or_ident(word: &str) -> TokenKind {
        match word {
            "整数" => TokenKind::TyInt,
            "小数" => TokenKind::TyFloat,
            "文字列" => TokenKind::TyString,
            "真偽" => TokenKind::TyBool,
            "無" => TokenKind::TyVoid,
            "整数列" => TokenKind::TyIntArray,
            "小数列" => TokenKind::TyFloatArray,
            "文字列列" => TokenKind::TyStringArray,
            "真偽列" => TokenKind::TyBoolArray,
            "関数" => TokenKind::KwFn,
            "返す" => TokenKind::KwReturn,
            "印刷" => TokenKind::KwPrint,
            "もし" => TokenKind::KwIf,
            "ならば" => TokenKind::KwThen,
            "違えば" => TokenKind::KwElse,
            "間" => TokenKind::KwWhile,
            "かつ" => TokenKind::KwAnd,
            "または" => TokenKind::KwOr,
            "否定" => TokenKind::KwNot,
            "繰り返す" => TokenKind::KwForRange,
            "から" => TokenKind::KwFrom,
            "各" => TokenKind::KwEach,
            "試す" => TokenKind::KwTry,
            "失敗" => TokenKind::KwCatch,
            "取り込む" => TokenKind::KwImport,
            "新配列" => TokenKind::KwNewArray,
            "抜ける" => TokenKind::KwBreak,
            "続ける" => TokenKind::KwContinue,
            "型" => TokenKind::KwType,
            "構造" => TokenKind::KwEnum,
            "照合" => TokenKind::KwMatch,
            "辞書" => TokenKind::KwMap,
            "配列" => TokenKind::KwArray,
            "省略可" => TokenKind::KwOption,
            "として" => TokenKind::KwAs,
            "公開" => TokenKind::KwPub,
            "定数" => TokenKind::KwConst,
            "真" => TokenKind::LitTrue,
            "偽" => TokenKind::LitFalse,
            other => TokenKind::Ident(other.to_string()),
        }
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        // Skip a leading ASCII shebang line (`#!/usr/bin/env hikari`) so `.hkr`
        // files can be made directly executable. Hikari's own comment marker is
        // the full-width `＃`, so an ASCII `#!` only ever appears here; consume
        // through the end of the line, keeping the line counter accurate.
        if self.peek() == Some('#') && self.source.get(self.pos + 1).copied() == Some('!') {
            while let Some(c) = self.peek() {
                if c == '\n' {
                    break;
                }
                self.advance();
            }
        }
        loop {
            self.skip_whitespace();
            let start_line = self.line;
            let start_col = self.col;
            let Some(ch) = self.peek() else {
                tokens.push(Token {
                    kind: TokenKind::Eof,
                    span: Span {
                        line: start_line,
                        col: start_col,
                        len: 1,
                    },
                });
                break;
            };

            let kind = match ch {
                'ー' => {
                    self.advance();
                    if self.peek() == Some('＞') {
                        self.advance();
                        TokenKind::Arrow
                    } else {
                        TokenKind::Minus
                    }
                }
                '＝' => {
                    self.advance();
                    if self.peek() == Some('＝') {
                        self.advance();
                        TokenKind::EqEq
                    } else {
                        TokenKind::Assign
                    }
                }
                '＜' => {
                    self.advance();
                    TokenKind::Lt
                }
                '＞' => {
                    self.advance();
                    TokenKind::Gt
                }
                '≦' => {
                    self.advance();
                    TokenKind::LtEq
                }
                '≧' => {
                    self.advance();
                    TokenKind::GtEq
                }
                '≠' => {
                    self.advance();
                    TokenKind::NotEq
                }
                '、' => {
                    self.advance();
                    TokenKind::Comma
                }
                '；' => {
                    self.advance();
                    TokenKind::Semi
                }
                '＋' => {
                    self.advance();
                    TokenKind::Plus
                }
                '＊' => {
                    self.advance();
                    TokenKind::Star
                }
                '／' => {
                    self.advance();
                    TokenKind::Slash
                }
                '％' => {
                    self.advance();
                    TokenKind::Percent
                }
                '｛' => {
                    self.advance();
                    TokenKind::LBrace
                }
                '｝' => {
                    self.advance();
                    TokenKind::RBrace
                }
                '（' => {
                    self.advance();
                    TokenKind::LParen
                }
                '）' => {
                    self.advance();
                    TokenKind::RParen
                }
                '【' => {
                    self.advance();
                    TokenKind::LBracket
                }
                '】' => {
                    self.advance();
                    TokenKind::RBracket
                }
                '：' => {
                    self.advance();
                    if self.peek() == Some('：') {
                        self.advance();
                        TokenKind::DoubleColon
                    } else {
                        TokenKind::Colon
                    }
                }
                '｜' => {
                    self.advance();
                    TokenKind::Pipe
                }
                '？' => {
                    self.advance();
                    TokenKind::Question
                }
                '「' => {
                    self.advance();
                    TokenKind::LitString(self.read_string_literal())
                }
                c if is_fullwidth_digit(c) => {
                    self.advance();
                    self.read_number(c)
                }
                _ => {
                    let word = self.read_word();
                    if word.is_empty() {
                        self.advance(); // skip unrecognised char
                        continue;
                    }
                    Self::keyword_or_ident(&word)
                }
            };

            let len = self.col.saturating_sub(start_col).max(1);
            tokens.push(Token {
                kind,
                span: Span {
                    line: start_line,
                    col: start_col,
                    len,
                },
            });
        }
        tokens
    }
}

fn is_fullwidth_digit(ch: char) -> bool {
    ('\u{FF10}'..='\u{FF19}').contains(&ch)
}

fn fw_digit_to_ascii(ch: char) -> char {
    char::from_u32(ch as u32 - 0xFF10 + b'0' as u32).unwrap()
}

// Returns true for full-width punctuation that acts as a token boundary.
// 'ー' (katakana long vowel mark, e.g. in エラー/コード) is deliberately
// excluded: it's only a Minus/Arrow token when it STARTS a token (handled
// by the dispatch in tokenize()), not when it appears inside a word already
// being read by read_word().
fn is_symbol(ch: char) -> bool {
    matches!(
        ch,
        '＝' | '；'
            | '＋'
            | '＊'
            | '／'
            | '％'
            | '｛'
            | '｝'
            | '（'
            | '）'
            | '「'
            | '」'
            | '＜'
            | '＞'
            | '≦'
            | '≧'
            | '≠'
            | '、'
            | '【'
            | '】'
            | '：'
            | '｜'
            | '？'
    )
}

#[cfg(test)]
mod tests;
